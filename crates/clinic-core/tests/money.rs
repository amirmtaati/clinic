use clinic_core::{Money, MoneyOverflow};
use proptest::prelude::*;

#[test]
fn stores_whole_rials_and_calculates_signed_amounts() {
    let charges = Money::from_rials(850_003);
    let adjustment = Money::from_rials(-30_002);
    assert_eq!(Money::ZERO.rials(), 0);
    assert_eq!(
        charges.checked_add(adjustment),
        Ok(Money::from_rials(820_001))
    );
    assert_eq!(
        adjustment.checked_sub(charges),
        Ok(Money::from_rials(-880_005))
    );
    assert_eq!(charges.checked_mul(3), Ok(Money::from_rials(2_550_009)));
}

#[test]
fn rejects_overflow_at_the_storage_limits() {
    let min = Money::from_rials(i64::MIN);
    let max = Money::from_rials(i64::MAX);
    let one = Money::from_rials(1);
    assert_eq!(max.checked_add(one), Err(MoneyOverflow));
    assert_eq!(min.checked_sub(one), Err(MoneyOverflow));
    assert_eq!(min.checked_mul(-1), Err(MoneyOverflow));
    assert_eq!(max.checked_mul(2), Err(MoneyOverflow));
    assert_eq!(min.checked_mul(0), Ok(Money::ZERO));
    assert_eq!(min.checked_sub(min), Ok(Money::ZERO));
}

fn narrow(rials: i128) -> Result<Money, MoneyOverflow> {
    i64::try_from(rials)
        .map(Money::from_rials)
        .map_err(|_| MoneyOverflow)
}

proptest! {
    #[test]
    fn checked_operations_match_a_wider_integer(a: i64, b: i64) {
        let left = Money::from_rials(a);
        let right = Money::from_rials(b);
        let wide_a = i128::from(a);
        let wide_b = i128::from(b);
        prop_assert_eq!(left.checked_add(right), narrow(wide_a + wide_b));
        prop_assert_eq!(left.checked_sub(right), narrow(wide_a - wide_b));
        prop_assert_eq!(left.checked_mul(b), narrow(wide_a * wide_b));
    }
}
