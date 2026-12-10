use std::num::NonZeroU64;

use clinic_core::{BillId, PatientId, PaymentId, VisitId};
use rusqlite::{params, Transaction};

use crate::Error;

fn allocate(tx: &Transaction<'_>, name: &str) -> Result<u64, Error> {
    let next: Option<i64> = tx.query_row(
        "SELECT next_value FROM sequences WHERE name = ?1",
        [name],
        |row| row.get(0),
    )?;
    let value = next.ok_or(Error::CounterExhausted)?;
    tx.execute(
        "UPDATE sequences SET next_value = ?1 WHERE name = ?2",
        params![value.checked_add(1), name],
    )?;
    u64::try_from(value).map_err(|_| Error::InvalidCounter)
}

/// Allocates a patient ID inside the transaction that inserts the patient.
///
/// # Errors
/// Returns an error when the counter is exhausted or the database write fails.
pub fn allocate_patient(tx: &Transaction<'_>) -> Result<PatientId, Error> {
    allocate(tx, "patient").map(PatientId::from_sequence)
}

macro_rules! record_allocator {
    ($func:ident, $kind:literal, $id:ty) => {
        #[doc = concat!("Allocates a ", $kind, " ID inside its insert transaction.")]
        ///
        /// # Errors
        /// Returns an error when the counter is exhausted or the database write fails.
        pub fn $func(tx: &Transaction<'_>) -> Result<$id, Error> {
            let counter = NonZeroU64::new(allocate(tx, $kind)?).ok_or(Error::InvalidCounter)?;
            Ok(<$id>::from_counter(counter))
        }
    };
}
record_allocator!(allocate_visit, "visit", VisitId);
record_allocator!(allocate_bill, "bill", BillId);
record_allocator!(allocate_payment, "payment", PaymentId);

/// A change recorded with its associated domain write.
pub struct AuditEntry<'a> {
    /// UTC Unix timestamp in seconds, supplied by the caller.
    pub at: i64,
    /// Identifier of the actor.
    pub actor: &'a str,
    /// Stable action name.
    pub action: &'a str,
    /// Domain entity type.
    pub entity: &'a str,
    /// Public ID of the affected entity.
    pub entity_id: &'a str,
    /// Structured JSON metadata.
    pub details_json: &'a str,
}

/// Appends an audit entry inside the transaction of the change.
///
/// # Errors
/// Returns the database error if insertion or JSON validation fails.
pub fn append_audit(tx: &Transaction<'_>, entry: &AuditEntry<'_>) -> Result<(), Error> {
    tx.execute(
        "INSERT INTO audit_log (at, actor, action, entity, entity_id, details_json)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            entry.at,
            entry.actor,
            entry.action,
            entry.entity,
            entry.entity_id,
            entry.details_json
        ],
    )?;
    Ok(())
}
