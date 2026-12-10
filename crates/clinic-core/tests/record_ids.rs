use clinic_core::{BillId, PaymentId, RecordIdError, VisitId};
use proptest::prelude::*;
use std::num::NonZeroU64;

#[test]
fn matches_spec_vectors_and_expands_at_one_million() -> Result<(), RecordIdError> {
    for text in [
        "V-000001",
        "V-000123",
        "V-999999",
        "V-1000000",
        "V-18446744073709551615",
    ] {
        assert_eq!(text.parse::<VisitId>()?.to_string(), text);
    }
    assert_eq!("B-۰۰۰٤56".parse::<BillId>()?.to_string(), "B-000456");
    assert_eq!("P-٠٠٠۷۸۹".parse::<PaymentId>()?.to_string(), "P-000789");
    Ok(())
}

#[test]
fn rejects_incorrect_kind_padding_range_and_characters() {
    for input in [
        "",
        "V",
        "V000001",
        "v-000001",
        "B-000001",
        "V-000000",
        "V-1",
        "V-0000001",
        "V-۰000001",
        "V-+00001",
        "V-00000１",
        " V-000001",
        "V-000001 ",
        "V-18446744073709551616",
    ] {
        assert!(input.parse::<VisitId>().is_err(), "{input}");
    }
    assert_eq!(
        "V-18446744073709551616".parse::<VisitId>(),
        Err(RecordIdError::Overflow)
    );
    assert!("P-000001".parse::<BillId>().is_err());
    assert!("V-000001".parse::<PaymentId>().is_err());
}

proptest! {
    #[test]
    fn round_trips_every_counter_type(counter in any::<NonZeroU64>()) {
        let visit = VisitId::from_counter(counter);
        let bill = BillId::from_counter(counter);
        let payment = PaymentId::from_counter(counter);
        prop_assert_eq!(visit.to_string().parse::<VisitId>().map(VisitId::counter), Ok(counter));
        prop_assert_eq!(bill.to_string().parse::<BillId>().map(BillId::counter), Ok(counter));
        prop_assert_eq!(payment.to_string().parse::<PaymentId>().map(PaymentId::counter), Ok(counter));
    }
}
