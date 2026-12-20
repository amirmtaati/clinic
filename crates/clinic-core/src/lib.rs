//! `clinic-core` — pure domain logic for the clinic app (no I/O, no clock, no randomness).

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

mod code_melli;
mod money;
mod patient_id;
mod phone_number;
mod record_id;

pub use code_melli::{CodeMelli, CodeMelliError};
pub use money::{Money, MoneyOverflow};
pub use patient_id::{PatientId, PatientIdError};
pub use phone_number::{PhoneNumber, PhoneNumberError};
pub use record_id::{BillId, PaymentId, RecordIdError, VisitId};

/// The name of this crate, as published in its `Cargo.toml`.
pub const CRATE_NAME: &str = "clinic-core";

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
        assert_eq!(crate_name(), "clinic-core");
    }
}
pub mod workflow;
