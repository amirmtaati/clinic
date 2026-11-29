use rusqlite::{params, Connection};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::temp_dir().join("clinic_sqlcipher_spike.db");
    let _ = std::fs::remove_file(&path);

    {
        let conn = Connection::open(&path)?;
        conn.pragma_update(None, "key", "correct-key")?;
        conn.execute("CREATE TABLE t (v TEXT)", [])?;
        conn.execute("INSERT INTO t (v) VALUES (?)", params!["سلام"])?;
    }

    // 1. File must not carry the plaintext SQLite header.
    let bytes = std::fs::read(&path)?;
    assert!(!bytes.starts_with(b"SQLite format 3"), "DB is NOT encrypted");

    // 2. Wrong key must fail.
    {
        let conn = Connection::open(&path)?;
        conn.pragma_update(None, "key", "wrong-key")?;
        let r: Result<String, _> = conn.query_row("SELECT v FROM t", [], |r| r.get(0));
        assert!(r.is_err(), "wrong key unexpectedly worked");
    }

    // 3. Correct key round-trips Persian text.
    {
        let conn = Connection::open(&path)?;
        conn.pragma_update(None, "key", "correct-key")?;
        let v: String = conn.query_row("SELECT v FROM t", [], |r| r.get(0))?;
        assert_eq!(v, "سلام");
        let ver: String = conn.query_row("PRAGMA cipher_version", [], |r| r.get(0))?;
        println!("cipher_version = {ver}");
    }

    std::fs::remove_file(&path)?;
    println!("SQLCipher OK (encrypted at rest, wrong key rejected, Persian round-trip)");
    Ok(())
}
