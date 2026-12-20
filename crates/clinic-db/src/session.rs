use crate::{
    api::{Command, Reply},
    queries, Database, Error,
};
use argon2::{password_hash::SaltString, Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use clinic_license::{State, Verified};
use rusqlite::{params, OptionalExtension};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Instant,
};
use zeroize::Zeroizing;
use Error::Rule;
type Result<T> = std::result::Result<T, Error>;

struct Session {
    db: Database,
    last: i64,
    activity: Instant,
    idle: i64,
}

/// Offline desktop session. Trust anchors and machine identity come only from the host.
pub struct Clinic {
    root: PathBuf,
    machine: String,
    keys: Vec<(String, [u8; 32])>,
    session: Option<Session>,
}

fn store(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut out = tempfile::NamedTempFile::new_in(path.parent().ok_or(Error::Configuration)?)?;
    out.write_all(bytes)?;
    out.as_file().sync_all()?;
    out.persist(path).map_err(|e| e.error)?;
    Ok(())
}
fn load(path: &Path) -> Result<Zeroizing<String>> {
    let mut data = Zeroizing::new(String::new());
    fs::File::open(path)?
        .take(16_385)
        .read_to_string(&mut data)?;
    Ok(data)
}
fn filename(path: &Path) -> Result<String> {
    Ok(path
        .file_name()
        .and_then(|v| v.to_str())
        .ok_or(Error::Configuration)?
        .into())
}
fn backups(dir: &Path) -> Result<Vec<String>> {
    fs::create_dir_all(dir)?;
    let mut names = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_file() && entry.path().extension().is_some_and(|v| v == "db") {
            names.push(filename(&entry.path())?);
        }
    }
    names.sort_unstable();
    names.reverse();
    Ok(names)
}
fn daily(db: &Database, dir: &Path, key: &[u8; 32], now: i64) -> Result<()> {
    let prefix = format!("daily-{:010}", now.div_euclid(clinic_license::DAY));
    let names = backups(dir)?;
    if names.iter().any(|name| name.starts_with(&prefix)) {
        return Ok(());
    }
    db.backup(key, dir, &prefix)?;
    for name in names.iter().filter(|s| s.starts_with("daily-")).skip(6) {
        fs::remove_file(dir.join(name))?;
    }
    Ok(())
}
fn observe(db: &mut Database, dir: &Path, now: i64) -> Result<i64> {
    let path = dir.join("last-seen");
    let previous = load(&path)?
        .parse::<i64>()
        .map_err(|_| Error::Configuration)?;
    let high = db.write(|tx| {
        let prior: Option<i64> = tx
            .query_row(
                "SELECT CAST(value AS INTEGER) FROM settings WHERE key='last_seen'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        let high = now.max(previous).max(prior.unwrap_or(now));
        if prior != Some(high) {
            tx.execute(
                "INSERT INTO settings(key,value,created_at,updated_at) VALUES('last_seen',?1,?1,?1)
             ON CONFLICT(key) DO UPDATE SET value=?1,updated_at=?1",
                [high],
            )?;
        }
        Ok(high)
    })?;
    if high > previous {
        store(&path, high.to_string().as_bytes())?;
    }
    Ok(high)
}
fn state_name(state: State) -> &'static str {
    match state {
        State::Active => "active",
        State::ExpiringSoon => "expiring_soon",
        State::Grace => "grace",
        State::Expired => "expired",
        State::Unlicensed => "unlicensed",
        State::Tampered => "tampered",
        State::Revoked => "revoked",
        State::ClockSuspect => "clock_suspect",
    }
}

impl Clinic {
    /// Create a locked host. Missing trust anchors fail closed.
    #[must_use]
    pub const fn new(root: PathBuf, machine: String, keys: Vec<(String, [u8; 32])>) -> Self {
        Self {
            root,
            machine,
            keys,
            session: None,
        }
    }
    fn verify(&self, file: &str, now: i64) -> Result<Verified> {
        let keys = self
            .keys
            .iter()
            .map(|(name, key)| (name.as_str(), *key))
            .collect::<Vec<_>>();
        clinic_license::verify(file, &keys, &self.machine, now).map_err(|_| Rule("invalid_license"))
    }
    fn access(&self, state: State) -> Reply {
        Reply::Access {
            state: state_name(state).into(),
            locked: self.session.is_none(),
            machine: self.machine.clone(),
        }
    }
    fn setup(&self, license: &str, owner: &str, password: &str, now: i64) -> Result<Reply> {
        let dir = self.root.join("store");
        if dir.exists() {
            return Err(Rule("already_configured"));
        }
        let verified = self.verify(license, now)?;
        let state = verified.state(now, now, false);
        if !state.writable() {
            return Err(Rule("read_only"));
        }
        if owner.trim().is_empty()
            || owner.len() > 512
            || !(6..=256).contains(&password.chars().count())
        {
            return Err(Rule("invalid_owner"));
        }
        let mut random = [0; 16];
        getrandom::fill(&mut random).map_err(|_| Error::Configuration)?;
        let salt = SaltString::encode_b64(&random).map_err(|_| Error::Configuration)?;
        let hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| Error::Configuration)?
            .to_string();
        fs::create_dir_all(&self.root)?;
        let tmp = tempfile::tempdir_in(&self.root)?;
        let wrapped = verified.provision().map_err(|_| Error::Configuration)?;
        store(&tmp.path().join("license.lic"), license.as_bytes())?;
        store(&tmp.path().join("wrapped"), &wrapped)?;
        store(&tmp.path().join("last-seen"), now.to_string().as_bytes())?;
        let key = self
            .verify(license, now)?
            .recover(&wrapped)
            .map_err(|_| Error::Configuration)?;
        let mut db = Database::open(&tmp.path().join("clinic.db"), &key, tmp.path())?;
        db.write(|tx|{
            tx.execute("INSERT INTO users(id,name,password_hash,created_at,updated_at) VALUES(1,?1,?2,?3,?3)",params![clinic_i18n::normalize_input(owner),hash,now])?;
            Ok(())
        })?;
        observe(&mut db, tmp.path(), now)?;
        drop(db);
        fs::rename(tmp.path(), dir)?;
        Ok(self.access(state))
    }
    fn unlock(&mut self, password: &str, now: i64) -> Result<Reply> {
        self.session = None;
        let dir = self.root.join("store");
        let file = load(&dir.join("license.lic"))?;
        let verified = self.verify(&file, now)?;
        let key = verified
            .recover(&fs::read(dir.join("wrapped"))?)
            .map_err(|_| Rule("invalid_license"))?;
        if !dir.join("clinic.db").is_file() {
            return Err(Rule("database_missing"));
        }
        let mut db = Database::open(&dir.join("clinic.db"), &key, &self.root.join("backups"))?;
        let hash = db.write(|tx| {
            Ok(
                tx.query_row("SELECT password_hash FROM users WHERE id=1", [], |r| {
                    r.get::<_, String>(0)
                })?,
            )
        })?;
        let hash = PasswordHash::new(&hash).map_err(|_| Error::Configuration)?;
        Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .map_err(|_| Rule("invalid_password"))?;
        let high = observe(&mut db, &dir, now)?;
        let state = verified.state(now, high, false);
        let Reply::Settings { idle_minutes, .. } = db.write(queries::settings)? else {
            return Err(Error::Configuration);
        };
        daily(&db, &self.root.join("backups"), &key, now)?;
        self.session = Some(Session {
            db,
            last: now,
            activity: Instant::now(),
            idle: i64::from(idle_minutes) * 60,
        });
        Ok(self.access(state))
    }

    /// Execute one authenticated operation using host time. No database handle leaves the host.
    ///
    /// # Errors
    /// Locked, invalid, read-only and storage errors never include secrets in IPC.
    pub fn call(&mut self, command: Command, now: i64) -> Result<Reply> {
        if self.session.as_ref().is_some_and(|s| {
            now.saturating_sub(s.last) >= s.idle
                || i64::try_from(s.activity.elapsed().as_secs()).is_ok_and(|n| n >= s.idle)
        }) {
            self.session = None;
        }
        let dir = self.root.join("store");
        match command {
            Command::Setup {
                license,
                owner,
                password,
            } => {
                return self.setup(
                    &Zeroizing::new(license),
                    &owner,
                    &Zeroizing::new(password),
                    now,
                )
            }
            Command::Unlock { password } => return self.unlock(&Zeroizing::new(password), now),
            Command::Lock => {
                self.session = None;
                return Ok(self.access(self.current_state(now)));
            }
            Command::Status if self.session.is_none() => {
                return Ok(self.access(self.current_state(now)))
            }
            Command::Renew { license } => {
                let file = Zeroizing::new(license);
                let verified = self.verify(&file, now)?;
                verified
                    .recover(&fs::read(dir.join("wrapped"))?)
                    .map_err(|_| Rule("invalid_license"))?;
                store(&dir.join("license.lic"), file.as_bytes())?;
                self.session = None;
                return Ok(self.access(self.current_state(now)));
            }
            _ => {}
        }
        if self.session.is_none() {
            return Err(Rule("locked"));
        }
        let verified = self.verify(&load(&dir.join("license.lic"))?, now)?;
        let key = verified
            .recover(&fs::read(dir.join("wrapped"))?)
            .map_err(|_| Rule("invalid_license"))?;
        let session = self.session.as_mut().ok_or(Rule("locked"))?;
        let high = observe(&mut session.db, &dir, now)?;
        let state = verified.state(now, high, false);
        if matches!(command, Command::Status) {
            return Ok(self.access(state));
        }
        let backup_dir = self.root.join("backups");
        if now.div_euclid(86400) > session.last.div_euclid(86400) {
            daily(&session.db, &backup_dir, &key, now)?;
        }
        session.last = now;
        session.activity = Instant::now();
        match command {
            Command::Run { request } => {
                if !state.writable() && !request.read_only() {
                    return Err(Rule("read_only"));
                }
                let reply = session.db.execute(&request, now)?;
                if let crate::api::Request::Configure { idle_minutes, .. } = request {
                    session.idle = i64::from(idle_minutes) * 60;
                }
                Ok(reply)
            }
            Command::Backup => Ok(Reply::File {
                name: filename(&session.db.backup(&key, &backup_dir, "manual")?)?,
            }),
            Command::Backups => Ok(Reply::Backups {
                names: backups(&backup_dir)?,
            }),
            Command::Restore { name } => {
                if !backups(&backup_dir)?.contains(&name) {
                    return Err(Rule("invalid_backup"));
                }
                session
                    .db
                    .restore(&backup_dir.join(name), &key, &backup_dir)?;
                self.session = None;
                Ok(self.access(state))
            }
            Command::Export => Ok(Reply::File {
                name: filename(&session.db.export(&self.root.join("exports"))?)?,
            }),
            _ => Err(Rule("invalid_request")),
        }
    }
    fn current_state(&self, now: i64) -> State {
        let dir = self.root.join("store");
        if !dir.exists() {
            return State::Unlicensed;
        }
        let Ok(file) = load(&dir.join("license.lic")) else {
            return State::Tampered;
        };
        let Ok(high) =
            load(&dir.join("last-seen")).and_then(|s| s.parse().map_err(|_| Error::Configuration))
        else {
            return State::Tampered;
        };
        self.verify(&file, now)
            .map_or(State::Tampered, |license| license.state(now, high, false))
    }
}
