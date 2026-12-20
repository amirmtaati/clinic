use clinic_i18n::{CalendarError, JalaliDate, TEHRAN_TIME_ZONE};

#[test]
fn converts_known_new_year_and_leap_day_pairs() -> Result<(), CalendarError> {
    for ((gy, gm, gd), (jy, jm, jd)) in [
        ((2021, 3, 20), (1399, 12, 30)),
        ((2021, 3, 21), (1400, 1, 1)),
        ((2024, 3, 20), (1403, 1, 1)),
        ((2025, 3, 20), (1403, 12, 30)),
        ((2025, 3, 21), (1404, 1, 1)),
        ((2026, 3, 21), (1405, 1, 1)),
    ] {
        let jalali = JalaliDate::new(jy, jm, jd)?;
        assert_eq!(jalali.to_gregorian(), (gy, gm, gd));
        assert_eq!(JalaliDate::from_gregorian(gy, gm, gd)?, jalali);
        assert_eq!(jalali.ymd(), (jy, jm, jd));
    }
    Ok(())
}

#[test]
fn rejects_invalid_civil_dates() {
    for (y, m, d) in [
        (1402, 12, 30),
        (1403, 7, 31),
        (1403, 0, 1),
        (1403, 13, 1),
        (1403, 1, 0),
    ] {
        assert!(JalaliDate::new(y, m, d).is_err());
    }
    assert!(JalaliDate::from_gregorian(2023, 2, 29).is_err());
}

#[test]
fn localizes_all_months_and_saturday_first_weekdays() -> Result<(), CalendarError> {
    for (m, expected) in (1..=12).zip([
        "فروردین",
        "اردیبهشت",
        "خرداد",
        "تیر",
        "مرداد",
        "شهریور",
        "مهر",
        "آبان",
        "آذر",
        "دی",
        "بهمن",
        "اسفند",
    ]) {
        assert_eq!(JalaliDate::new(1405, m, 1)?.month_name(), expected);
    }
    for (i, name) in (0..7).zip([
        "شنبه",
        "یک‌شنبه",
        "دوشنبه",
        "سه‌شنبه",
        "چهارشنبه",
        "پنج‌شنبه",
        "جمعه",
    ]) {
        let date = JalaliDate::new(1405, 1, 1 + i)?;
        assert_eq!(date.weekday_name(), name);
        assert_eq!(date.weekday_index(), i);
    }
    assert_eq!(JalaliDate::new(1405, 1, 1)?.to_string(), "۱ فروردین ۱۴۰۵");
    Ok(())
}

#[test]
fn converts_instants_using_clinic_zone_and_historical_dst() -> Result<(), CalendarError> {
    // At 20:00 UTC, Tehran crossed midnight in July 2021 (+04:30), but not July 2024 (+03:30).
    for (unix, utc, local) in [
        (1_625_169_600, (2021, 7, 1), (2021, 7, 2)),
        (1_719_864_000, (2024, 7, 1), (2024, 7, 1)),
    ] {
        assert_eq!(
            JalaliDate::from_unix_seconds(unix, "UTC")?.to_gregorian(),
            utc
        );
        assert_eq!(
            JalaliDate::from_unix_seconds(unix, TEHRAN_TIME_ZONE)?.to_gregorian(),
            local
        );
    }
    assert!(JalaliDate::from_unix_seconds(0, "Unknown/Zone").is_err());
    assert!(JalaliDate::from_unix_seconds(i64::MAX, "UTC").is_err());
    Ok(())
}

#[test]
fn round_trips_every_gregorian_day_from_1900_through_2100() -> Result<(), Box<dyn std::error::Error>>
{
    let mut date = jiff::civil::date(1900, 1, 1);
    while date.year() <= 2100 {
        let gregorian = (
            i32::from(date.year()),
            date.month().unsigned_abs(),
            date.day().unsigned_abs(),
        );
        let jalali = JalaliDate::from_gregorian(gregorian.0, gregorian.1, gregorian.2)?;
        let (y, m, d) = jalali.ymd();
        assert_eq!(JalaliDate::new(y, m, d)?.to_gregorian(), gregorian);
        date = date.tomorrow()?;
    }
    Ok(())
}

#[test]
fn local_buckets_follow_nowruz_and_saturday() -> Result<(), CalendarError> {
    let first = JalaliDate::new(1405, 1, 1)?;
    let start = first.at_minute(0)?;
    assert_eq!(start, 1_774_038_600);
    assert_eq!(first.next_boundary("week")?.ymd(), (1405, 1, 8));
    let last = JalaliDate::new(1404, 12, 29)?;
    for unit in ["day", "week", "month", "quarter", "year"] {
        assert_eq!(last.next_boundary(unit)?, first);
    }
    assert_eq!(first.next_boundary("quarter")?.ymd(), (1405, 4, 1));
    assert_eq!(first.at_minute(90)?, start + 5400);
    assert!(first.at_minute(1440).is_err());
    assert!(first.next_boundary("other").is_err());
    Ok(())
}
