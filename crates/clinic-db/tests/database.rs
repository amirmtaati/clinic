use clinic_db::Database;
use tempfile::tempdir;

#[test]
fn encrypted_file_reopens_only_with_the_right_key() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let path = dir.path().join("clinic.db");
    let backups = dir.path().join("backups");
    let key = [17; 32];
    drop(Database::open(&path, &key, &backups)?);
    assert!(!std::fs::read(&path)?.starts_with(b"SQLite format 3"));
    assert!(Database::open(&path, &[18; 32], &backups).is_err());
    drop(Database::open(&path, &key, &backups)?);
    assert!(!backups.exists());
    Ok(())
}

use clinic_db::{
    allocate_bill, allocate_patient, allocate_payment, allocate_visit, append_audit, AuditEntry,
};
use rusqlite::Connection;
use std::{
    path::Path,
    sync::{Arc, Barrier},
    thread,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

mod fixture {
    refinery::embed_migrations!("migrations");
}

fn fixture_connection(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.key(Some("main"), format!("x'{}'", "11".repeat(32)), false)?;
    Ok(conn)
}

#[test]
fn migration_preserves_live_wal_data_and_encrypted_previous_schema() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("clinic.db");
    let backups = dir.path().join("backups");
    let mut previous = fixture_connection(&path)?;
    previous.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0;")?;
    fixture::migrations::runner()
        .set_target(refinery::Target::Version(1))
        .run(&mut previous)?;
    previous.execute(
        "UPDATE sequences SET next_value = 500 WHERE name = 'patient'",
        [],
    )?;
    std::fs::write(&backups, b"cannot use a file as a directory")?;
    assert!(Database::open(&path, &[17; 32], &backups).is_err());
    assert_eq!(version(&previous)?, 1);
    std::fs::remove_file(&backups)?;
    let mut db = Database::open(&path, &[17; 32], &backups)?;
    assert_eq!(db.write(allocate_patient)?.to_string(), "F1");
    assert_eq!(version(&previous)?, 3);
    let files = std::fs::read_dir(&backups)?.collect::<Result<Vec<_>, _>>()?;
    assert_eq!(files.len(), 2);
    let snapshot_for = |prefix: &str| {
        files.iter().map(std::fs::DirEntry::path).find(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(prefix))
        })
    };
    let file = snapshot_for("before-v2-").ok_or("missing snapshot")?;
    let v2 = fixture_connection(&snapshot_for("before-v3-").ok_or("missing v2 snapshot")?)?;
    assert_eq!(version(&v2)?, 2);
    assert_eq!(
        v2.query_row("SELECT count(*) FROM audit_log", [], |r| r.get::<_, i64>(0))?,
        0
    );
    assert!(Connection::open(&file)?
        .query_row("SELECT count(*) FROM sqlite_schema", [], |r| r
            .get::<_, i64>(0))
        .is_err());
    let snapshot = fixture_connection(&file)?;
    assert_eq!(version(&snapshot)?, 1);
    let next: i64 = snapshot.query_row(
        "SELECT next_value FROM sequences WHERE name='patient'",
        [],
        |row| row.get(0),
    )?;
    assert_eq!(next, 500);
    drop(snapshot);
    drop(v2);
    drop(Database::open(&path, &[17; 32], &backups)?);
    assert_eq!(std::fs::read_dir(backups)?.count(), 2);
    Ok(())
}

fn version(conn: &Connection) -> rusqlite::Result<i64> {
    conn.query_row(
        "SELECT max(version) FROM refinery_schema_history",
        [],
        |r| r.get(0),
    )
}

#[test]
fn counters_and_audit_commit_or_roll_back_with_record_insert() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("clinic.db");
    let backups = dir.path().join("backups");
    let mut db = Database::open(&path, &[17; 32], &backups)?;
    db.write(|tx| {
        tx.execute_batch("CREATE TABLE fixture_patients(id TEXT PRIMARY KEY, name TEXT UNIQUE)")?;
        assert_eq!(allocate_bill(tx)?.to_string(), "B-000001");
        assert_eq!(allocate_payment(tx)?.to_string(), "P-000001");
        assert_eq!(allocate_visit(tx)?.to_string(), "V-000001");
        Ok(())
    })?;
    let insert = |db: &mut Database, name: &str| {
        db.write(|tx| {
            let id = allocate_patient(tx)?.to_string();
            append_audit(
                tx,
                &AuditEntry {
                    at: 0,
                    actor: "test",
                    action: "create",
                    entity: "patient",
                    entity_id: &id,
                    details_json: "{}",
                },
            )?;
            tx.execute("INSERT INTO fixture_patients VALUES (?1, ?2)", [&id, name])?;
            Ok(id)
        })
    };
    assert_eq!(insert(&mut db, "الف")?, "A1");
    assert!(insert(&mut db, "الف").is_err());
    drop(db);
    let mut db = Database::open(&path, &[17; 32], &backups)?;
    assert_eq!(insert(&mut db, "ب")?, "A2");
    db.write(|tx| {
        let count: i64 = tx.query_row("SELECT count(*) FROM audit_log", [], |r| r.get(0))?;
        assert_eq!(count, 2);
        for sql in [
            "UPDATE audit_log SET action='edit'",
            "DELETE FROM audit_log",
            "INSERT OR REPLACE INTO audit_log SELECT * FROM audit_log",
        ] {
            assert!(tx.execute(sql, []).is_err());
        }
        Ok(())
    })?;
    Ok(())
}

#[test]
fn independent_connections_serialize_allocations() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("clinic.db");
    let backups = dir.path().join("backups");
    let barrier = Arc::new(Barrier::new(2));
    let mut handles = Vec::new();
    for _ in 0..2 {
        let mut db = Database::open(&path, &[17; 32], &backups)?;
        let start = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            start.wait();
            db.write(|tx| {
                let id = allocate_visit(tx)?.to_string();
                tx.execute_batch("CREATE TABLE IF NOT EXISTS fixture_visits(id TEXT PRIMARY KEY)")?;
                tx.execute("INSERT INTO fixture_visits VALUES (?)", [&id])?;
                Ok(id)
            })
        }));
    }
    let mut ids = Vec::new();
    for handle in handles {
        ids.push(handle.join().map_err(|_| "writer panicked")??);
    }
    ids.sort();
    assert_eq!(ids, ["V-000001", "V-000002"]);
    Ok(())
}

#[test]
fn refuses_incompatible_or_corrupt_migration_history() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("clinic.db");
    let backups = dir.path().join("backups");
    let mut db = Database::open(&path, &[17; 32], &backups)?;
    let external = fixture_connection(&path)?;
    external.execute(
        "UPDATE refinery_schema_history SET version=4 WHERE version=3",
        [],
    )?;
    assert!(matches!(
        db.write(allocate_visit),
        Err(clinic_db::Error::UnknownSchema)
    ));
    assert!(matches!(
        Database::open(&path, &[17; 32], &backups),
        Err(clinic_db::Error::UnknownSchema)
    ));
    external.execute(
        "UPDATE refinery_schema_history SET version=3, applied_on='bad timestamp' WHERE version=4",
        [],
    )?;
    assert!(matches!(
        Database::open(&path, &[17; 32], &backups),
        Err(clinic_db::Error::UnknownSchema)
    ));
    assert!(!backups.exists());
    Ok(())
}

#[test]
fn last_counter_commits_once_and_exhaustion_survives_reopen() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("clinic.db");
    let backups = dir.path().join("backups");
    let mut db = Database::open(&path, &[17; 32], &backups)?;
    db.write(|tx| {
        tx.execute(
            "UPDATE sequences SET next_value=? WHERE name='visit'",
            [i64::MAX],
        )?;
        assert_eq!(allocate_visit(tx)?.to_string(), "V-9223372036854775807");
        Ok(())
    })?;
    drop(db);
    let mut db = Database::open(&path, &[17; 32], &backups)?;
    assert!(matches!(
        db.write(allocate_visit),
        Err(clinic_db::Error::CounterExhausted)
    ));
    assert_eq!(db.write(allocate_bill)?.to_string(), "B-000001");
    Ok(())
}

#[test]
fn snapshot_restore_and_export() -> TestResult {
    let dir = tempdir()?;
    let key = [17; 32];
    let mut db = Database::open(&dir.path().join("clinic.db"), &key, dir.path())?;
    db.write(allocate_patient)?;
    let file = db.backup(&key, dir.path(), "manual")?;
    db.write(allocate_patient)?;
    assert!(db.restore(&file, &[18; 32], dir.path()).is_err());
    db.restore(&file, &key, dir.path())?;
    assert_eq!(db.write(allocate_patient)?.to_string(), "A3");
    let output = db.export(dir.path())?;
    let data: serde_json::Value = serde_json::from_slice(&std::fs::read(output)?)?;
    assert!(data.get("patients").is_some());
    assert!(data.get("users").is_none());
    Ok(())
}
