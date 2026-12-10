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
            snapshot(connection, key, backup_dir, migration.version())?;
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

fn snapshot(connection: &Connection, key: &[u8; 32], dir: &Path, target: i32) -> Result<(), Error> {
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
    let path = dir.join(format!("before-v{target}-{filename}.db"));
    temp.persist_noclobber(path).map_err(|e| e.error)?;
    #[cfg(unix)]
    fs::File::open(dir)?.sync_all()?;
    Ok(())
}
