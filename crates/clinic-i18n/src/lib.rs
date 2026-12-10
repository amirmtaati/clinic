//! `clinic-i18n` — Jalali calendar, Persian digits, number and currency formatting.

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

mod calendar;
mod display;
mod normalization;

pub use calendar::{CalendarError, JalaliDate, TEHRAN_TIME_ZONE};
pub use display::{format_currency, format_integer, persian_digits, CurrencyUnit};
pub use normalization::{ascii_digit, normalize_input, search_key};

/// The name of this crate, as published in its `Cargo.toml`.
pub const CRATE_NAME: &str = "clinic-i18n";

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
        assert_eq!(crate_name(), "clinic-i18n");
    }
}
