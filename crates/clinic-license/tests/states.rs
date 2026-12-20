use clinic_license::{State, DAY};

#[test]
fn boundary_and_policy() {
    for (remaining, expected) in [
        (14 * DAY + 1, State::Active),
        (14 * DAY, State::ExpiringSoon),
        (1, State::ExpiringSoon),
        (0, State::Grace),
        (-7 * DAY, State::Grace),
        (-7 * DAY - 1, State::Expired),
    ] {
        assert_eq!(State::at(remaining, 0, 0, false), expected);
    }
    assert_eq!(State::at(100, 0, 300, false), State::ExpiringSoon);
    assert_eq!(State::at(100, 0, 301, false), State::ClockSuspect);
    assert_eq!(State::at(100, 0, 0, true), State::Revoked);
    for state in [
        State::Expired,
        State::Revoked,
        State::ClockSuspect,
        State::Unlicensed,
        State::Tampered,
    ] {
        assert!(!state.writable());
    }
    for state in [State::Active, State::ExpiringSoon, State::Grace] {
        assert!(state.writable());
    }
}
