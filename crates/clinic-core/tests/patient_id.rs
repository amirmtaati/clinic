use clinic_core::{PatientId, PatientIdError};
use proptest::prelude::*;

#[test]
fn matches_the_required_sequence_vectors() {
    for (sequence, expected) in [
        (0, "A1"),
        (99, "A100"),
        (100, "B1"),
        (199, "B100"),
        (2599, "Z100"),
        (2600, "AA1"),
        (2700, "AB1"),
        (70_199, "ZZ100"),
        (70_200, "AAA1"),
        (9_223_372_036_854_775_807, "YCIMCHDPSVKA8"),
        (u64::MAX, "AXFRZFPIGMRVA16"),
    ] {
        let id = PatientId::from_sequence(sequence);
        assert_eq!(id.to_string(), expected);
        assert_eq!(
            expected.parse::<PatientId>().map(PatientId::sequence),
            Ok(sequence)
        );
    }
}

#[test]
fn accepts_localized_digits_and_emits_ascii_storage_form() {
    for input in ["AA۱۰۰", "AA١٠٠", "AA۱0٠"] {
        assert_eq!(
            input.parse::<PatientId>().map(|id| id.to_string()),
            Ok(String::from("AA100"))
        );
    }
}

#[test]
fn rejects_malformed_and_noncanonical_ids() {
    for input in [
        "", "A", "1", "a1", "A0", "A01", "A۰۱", "A101", "A1000", "A+1", "A1B", " A1", "A1 ", "A١ ",
        "A１", "آ1",
    ] {
        assert_eq!(
            input.parse::<PatientId>(),
            Err(PatientIdError::InvalidFormat),
            "{input}"
        );
    }
}

#[test]
fn rejects_sequences_outside_the_supported_integer_range() {
    for input in ["AXFRZFPIGMRVA17", "AXFRZFPIGMRVB1", "ZZZZZZZZZZZZZZZZZZZZ1"] {
        assert_eq!(
            input.parse::<PatientId>(),
            Err(PatientIdError::SequenceOverflow)
        );
    }
}

proptest! {
    #[test]
    fn round_trips_full_width_sequences(sequence: u64) {
        let id = PatientId::from_sequence(sequence);
        prop_assert_eq!(id.to_string().parse::<PatientId>().map(PatientId::sequence), Ok(sequence));
    }
}
