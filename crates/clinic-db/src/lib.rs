//! `clinic-db` — SQLite/SQLCipher persistence, repositories and migrations.

#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod api;
mod database;
mod operations;
mod queries;
mod records;
mod session;
pub use session::Clinic;

pub use database::Database;
pub use records::{
    allocate_bill, allocate_patient, allocate_payment, allocate_visit, append_audit, AuditEntry,
};

/// Database operations fail closed on incompatible schemas, key errors, or backup failure.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A domain constraint failed. Only static error codes may cross IPC.
    #[error("{0}")]
    Rule(&'static str),
    /// `SQLCipher` could not complete the operation.
    #[error("database operation failed")]
    Sql(#[from] rusqlite::Error),
    /// A filesystem operation failed.
    #[error("database filesystem operation failed")]
    Io(#[from] std::io::Error),
    /// Migration history or a schema upgrade failed.
    #[error("database migration failed")]
    Migration(#[from] refinery::Error),
    /// The database has no recognized migration history.
    #[error("unrecognized database schema")]
    UnknownSchema,
    /// A required database configuration or snapshot check failed.
    #[error("database configuration or snapshot validation failed")]
    Configuration,
    /// No further IDs are available for this counter.
    #[error("identifier counter exhausted")]
    CounterExhausted,
    /// A stored counter is invalid.
    #[error("invalid stored identifier counter")]
    InvalidCounter,
}

/// The name of this crate, as published in its `Cargo.toml`.
pub const CRATE_NAME: &str = "clinic-db";

/// Returns [`CRATE_NAME`]; a trivial pure function proving the test harness works.
#[must_use]
pub const fn crate_name() -> &'static str {
    CRATE_NAME
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_name_matches_constant() {
        assert_eq!(crate_name(), CRATE_NAME);
        assert_eq!(crate_name(), "clinic-db");
    }
}
