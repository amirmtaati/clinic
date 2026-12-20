#![allow(clippy::unwrap_used)]
use clinic_core::{workflow::*, Money};
use proptest::prelude::*;
fn m(n: i64) -> Money {
    Money::from_rials(n)
}
#[test]
fn rules() {
    assert!(transition("scheduled", "checked_in"));
    assert!(transition("checked_in", "in_progress"));
    assert!(transition("in_progress", "completed"));
    assert!(transition("scheduled", "no_show"));
    assert!(transition("scheduled", "cancelled"));
    assert!(!transition("scheduled", "completed"));
    assert!(!transition("completed", "cancelled"));
    assert_eq!(
        bill(&[(m(150), 2), (m(20), 1)], m(50)),
        Some((m(320), m(270)))
    );
    assert!(bill(&[], m(0)).is_none());
    assert!(bill(&[(m(i64::MAX), 2)], m(0)).is_none());
    assert!(bill(&[(m(1), 0)], m(0)).is_none());
    assert!(bill(&[(m(1), 1)], m(2)).is_none());
    assert!(bill(&[(m(-1), 1)], m(0)).is_none());
    let s = Stock::default().apply(3, Some(m(100)), false).unwrap().0;
    let (s, cost) = s.apply(-2, None, false).unwrap();
    assert_eq!(cost, m(67));
    assert!(s.apply(-2, None, false).is_none());
    assert_eq!(s.apply(-2, None, true).unwrap().0.quantity, -1);
    let (s, cost) = s.apply(-1, None, false).unwrap();
    assert_eq!(cost, m(33));
    assert_eq!(s.value, m(0));
    assert!(s.apply(-1, Some(m(10)), true).is_none());
    assert!(s.apply(0, None, false).is_none());
    assert_eq!(cash(m(160), m(30), m(50)), Some((m(80), m(80))));
}
proptest! {
    #[test]
    fn payment_and_bill_properties(price in 0..1_000_000_i64, qty in 1..100_i64, discount in 0..100_i64,paid in 0..100_i64, amount in 0..100_i64){
        let result=bill(&[(m(price),qty)],m(discount));
        let due=price*qty-discount;
        prop_assert_eq!(result.map(|(_,v)|v.rials()),(due>=0).then_some(due));
        prop_assert_eq!(can_pay(m(due),m(paid),m(amount)),amount>0 && paid+amount<=due);
    }
    #[test]
    fn ledger_sum(deltas in prop::collection::vec(-100..100_i64,1..100)){
        let mut s=Stock::default();
        for delta in deltas.iter().copied().filter(|n| *n!=0){
            s=s.apply(delta,(delta>0).then_some(m(2*delta)),true).unwrap().0;
        }
        prop_assert_eq!(s.quantity,deltas.iter().sum::<i64>());
    }
}
