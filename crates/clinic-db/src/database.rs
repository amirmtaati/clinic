use std::{
    fs::{self, OpenOptions},
    io::Write as _,
    path::{Path, PathBuf},
    time::Duration,
};

use rusqlite::{
    backup::{Backup, StepResult},
    Connection, Transaction, TransactionBehavior,
};
use zeroize::Zeroizing;

use crate::Error;

mod embedded {
    refinery::embed_migrations!("migrations");
}

/// An encrypted clinic database with verified embedded migrations.
pub struct Database {
    connection: Connection,
    lock_path: PathBuf,
    version: i32,
}

impl Database {
    /// Opens or initializes a database using the unwrapped 32-byte database key.
    /// Existing versions are backed up to the configured directory before each upgrade.
    ///
    /// # Errors
    /// Returns an error for an incorrect key, incompatible schema, or failed backup or migration.
    pub fn open(path: &Path, key: &[u8; 32], backup_dir: &Path) -> Result<Self, Error> {
        let lock_path = std::path::absolute(path)?.with_added_extension("migration-lock");
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)?;
        lock.lock()?;
        let mut connection = keyed_connection(path, key)?;
        let mode: String = connection.query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))?;
        if mode != "wal" {
            return Err(Error::Configuration);
        }
        connection.execute_batch(
            "PRAGMA foreign_keys=ON; PRAGMA recursive_triggers=ON; PRAGMA synchronous=FULL;",
        )?;
        let version = migrate(&mut connection, key, backup_dir)?;
        Ok(Self {
            connection,
            lock_path,
            version,
        })
    }

    /// Runs a repository operation under an immediate write transaction. An error rolls back
    /// all its changes, including counter updates and audit entries.
    ///
    /// # Errors
    /// Propagates errors from acquiring the transaction, the operation, or commit.
    pub fn write<T>(
        &mut self,
        operation: impl FnOnce(&Transaction<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.lock_path)?;
        lock.lock_shared()?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current: i32 = tx.query_row(
            "SELECT max(version) FROM refinery_schema_history",
            [],
            |r| r.get(0),
        )?;
        if current != self.version {
            return Err(Error::UnknownSchema);
        }
        let result = operation(&tx)?;
        tx.commit()?;
        Ok(result)
    }
}

fn keyed_connection(path: &Path, key: &[u8; 32]) -> Result<Connection, Error> {
    let connection = Connection::open(path)?;
    let mut raw = Zeroizing::new(Vec::with_capacity(67));
    raw.extend_from_slice(b"x'");
    for byte in key {
        write!(*raw, "{byte:02x}")?;
    }
    raw.push(b'\'');
    connection.key(Some("main"), raw.as_slice(), false)?;
    connection.busy_timeout(Duration::from_secs(5))?;
    connection.query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(()))?;
    Ok(connection)
}

fn migrate(connection: &mut Connection, key: &[u8; 32], backup_dir: &Path) -> Result<i32, Error> {
    let runner = embedded::migrations::runner().set_grouped(true);
    let has_history: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='refinery_schema_history')",
        [], |row| row.get(0))?;
    if has_history {
        let version = verify_history(connection, runner.get_migrations())?;
        for migration in runner
            .get_migrations()
            .iter()
            .filter(|m| m.version() > version)
        {
            snapshot(
                connection,
                key,
                backup_dir,
                &format!("before-v{}", migration.version()),
            )?;
            embedded::migrations::runner()
                .set_grouped(true)
                .set_target(refinery::Target::Version(migration.version()))
                .run(connection)?;
        }
    } else {
        let populated: bool =
            connection.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema)", [], |r| {
                r.get(0)
            })?;
        if populated {
            return Err(Error::UnknownSchema);
        }
    }
    // Also verify checksums and reject newer or divergent history on ordinary opens.
    runner.run(connection)?;
    runner
        .get_migrations()
        .last()
        .map(refinery::Migration::version)
        .ok_or(Error::UnknownSchema)
}

// Verify the exact prefix before passing persisted metadata to refinery, whose
// SQLite driver assumes that its timestamp and checksum strings are parseable.
fn verify_history(
    connection: &Connection,
    migrations: &[refinery::Migration],
) -> Result<i32, Error> {
    let mut statement = connection.prepare(
        "SELECT version, name, applied_on, checksum FROM refinery_schema_history ORDER BY version",
    )?;
    let mut rows = statement.query([])?;
    let mut expected = migrations.iter();
    let mut version = 0;
    while let Some(row) = rows.next()? {
        let migration = expected.next().ok_or(Error::UnknownSchema)?;
        version = row.get(0)?;
        let name: String = row.get(1)?;
        let timestamp: String = row.get(2)?;
        let checksum: String = row.get(3)?;
        if version != migration.version()
            || name != migration.name()
            || checksum.parse::<u64>().ok() != Some(migration.checksum())
            || time::OffsetDateTime::parse(
                &timestamp,
                &time::format_description::well_known::Rfc3339,
            )
            .is_err()
        {
            return Err(Error::UnknownSchema);
        }
    }
    Ok(version)
}

fn snapshot(
    connection: &Connection,
    key: &[u8; 32],
    dir: &Path,
    prefix: &str,
) -> Result<PathBuf, Error> {
    fs::create_dir_all(dir)?;
    let temp = tempfile::NamedTempFile::new_in(dir)?;
    let mut copy = keyed_connection(temp.path(), key)?;
    if Backup::new(connection, &mut copy)?.step(-1)? != StepResult::Done {
        return Err(Error::Configuration);
    }
    let check: String = copy.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if check != "ok" {
        return Err(Error::Configuration);
    }
    copy.close().map_err(|(_, err)| err)?;
    temp.as_file().sync_all()?;
    let filename = temp
        .path()
        .file_name()
        .ok_or(Error::Configuration)?
        .to_string_lossy();
    let path = dir.join(format!("{prefix}-{filename}.db"));
    temp.persist_noclobber(&path).map_err(|e| e.error)?;
    #[cfg(unix)]
    fs::File::open(dir)?.sync_all()?;
    Ok(path)
}

impl Database {
    /// Publish an encrypted, integrity-checked backup without overwriting any existing file.
    ///
    /// # Errors
    /// Returns an error if the copy or integrity check fails.
    pub fn backup(&self, key: &[u8; 32], dir: &Path, prefix: &str) -> Result<PathBuf, Error> {
        if !prefix
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(Error::Configuration);
        }
        snapshot(&self.connection, key, dir, prefix)
    }

    /// Validate a same-version snapshot and restore through SQLite's atomic backup API.
    ///
    /// # Errors
    /// Rejects incompatible snapshots or failure to preserve the current database.
    pub fn restore(&mut self, path: &Path, key: &[u8; 32], dir: &Path) -> Result<(), Error> {
        if !path.is_file() {
            return Err(Error::Configuration);
        }
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.lock_path)?;
        lock.lock()?;
        let mut source = keyed_connection(path, key)?;
        let source = source.transaction()?;
        let version = verify_history(&source, embedded::migrations::runner().get_migrations())?;
        if version != self.version
            || source.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))? != "ok"
            || source.prepare("PRAGMA foreign_key_check")?.exists([])?
        {
            return Err(Error::Configuration);
        }
        // The source and destination must be protected by the same DEK.
        let live = self.connection.path().ok_or(Error::Configuration)?;
        drop(keyed_connection(Path::new(live), key)?);
        self.backup(key, dir, "before-restore")?;
        // Preserve all live public ID high-water marks, including exhausted counters.
        // Stage first so a failed restore cannot publish half-reconciled data.
        let staging = tempfile::NamedTempFile::new_in(dir)?;
        let mut restored = keyed_connection(staging.path(), key)?;
        if Backup::new(&source, &mut restored)?.step(-1)? != StepResult::Done {
            return Err(Error::Configuration);
        }
        let mut counters = self
            .connection
            .prepare("SELECT name,next_value FROM sequences")?;
        let mut rows = counters.query([])?;
        while let Some(row) = rows.next()? {
            let name: String = row.get(0)?;
            let next: Option<i64> = row.get(1)?;
            if restored.execute(
                "UPDATE sequences SET next_value=max(next_value,?) WHERE name=?",
                rusqlite::params![next, name],
            )? != 1
            {
                return Err(Error::Configuration);
            }
        }
        drop(rows);
        drop(counters);
        if Backup::new(&restored, &mut self.connection)?.step(-1)? != StepResult::Done {
            return Err(Error::Configuration);
        }
        Ok(())
    }

    /// Stream a consistent JSON export into a private file, excluding credentials and search keys.
    ///
    /// # Errors
    /// No file is published on serialization, storage or database errors.
    pub fn export(&mut self, dir: &Path) -> Result<PathBuf, Error> {
        fs::create_dir_all(dir)?;
        let mut file = tempfile::Builder::new()
            .prefix("clinic-")
            .suffix(".json")
            .tempfile_in(dir)?;
        self.write(|tx| {
            let mut writer = std::io::BufWriter::new(file.as_file_mut());
            writer.write_all(b"{")?;
            for (index, (table, sql)) in EXPORT.iter().enumerate() {
                if index > 0 {
                    writer.write_all(b",")?;
                }
                write!(writer, "\"{table}\":[")?;
                let mut statement = tx.prepare(sql)?;
                let mut cursor = statement.query([])?;
                let mut first = true;
                while let Some(row) = cursor.next()? {
                    if !first {
                        writer.write_all(b",")?;
                    }
                    first = false;
                    let mut object = serde_json::Map::new();
                    for (i, name) in row.as_ref().column_names().enumerate() {
                        if matches!(name, "id" | "search" | "sort_key") {
                            continue;
                        }
                        let value = match row.get_ref(i)? {
                            rusqlite::types::ValueRef::Null => serde_json::Value::Null,
                            rusqlite::types::ValueRef::Integer(n) => {
                                serde_json::Value::String(n.to_string())
                            }
                            rusqlite::types::ValueRef::Text(_) => {
                                serde_json::Value::String(row.get(i)?)
                            }
                            _ => return Err(Error::Configuration),
                        };
                        object.insert(name.into(), value);
                    }
                    serde_json::to_writer(&mut writer, &object).map_err(std::io::Error::other)?;
                }
                writer.write_all(b"]")?;
            }
            writer.write_all(b"}")?;
            writer.flush()?;
            Ok(())
        })?;
        file.as_file().sync_all()?;
        Ok(file.keep().map_err(|e| e.error)?.1)
    }
}

const EXPORT: &[(&str, &str)] = &[
    ("patients", "SELECT * FROM patients"),
    ("insurance_providers", "SELECT * FROM insurance_providers"),
    ("services", "SELECT * FROM services"),
    ("service_consumables", "SELECT * FROM service_consumables"),
    ("items", "SELECT * FROM items"),
    ("stock_movements", "SELECT * FROM stock_movements"),
    ("visits", "SELECT * FROM visits"),
    ("visit_services", "SELECT * FROM visit_services"),
    ("bills", "SELECT * FROM balances"),
    ("bill_lines", "SELECT * FROM bill_lines"),
    ("payments", "SELECT * FROM payments"),
    ("expenses", "SELECT * FROM expenses"),
    ("settings", "SELECT * FROM settings WHERE key='clinic'"),
    ("audit_log", "SELECT * FROM audit_log"),
];
