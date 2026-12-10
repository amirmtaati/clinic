use std::fmt;

use icu_calendar::{cal::Persian, types::Weekday, Date, Iso};
use jiff::{tz::TimeZoneDatabase, Timestamp};

use crate::persian_digits;

/// Default clinic time zone when settings have not selected another.
pub const TEHRAN_TIME_ZONE: &str = "Asia/Tehran";

/// Invalid calendar input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CalendarError {
    /// Invalid year, month, or day in the specified calendar.
    #[error("invalid civil date")]
    InvalidDate,
    /// The instant lies outside the time zone library's supported range.
    #[error("unsupported timestamp")]
    InvalidTimestamp,
    /// The supplied IANA identifier is unknown.
    #[error("unknown time zone")]
    UnknownTimeZone,
}

/// A civil date in the Persian (Solar Hijri) calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JalaliDate(Date<Persian>);

impl JalaliDate {
    /// Constructs a validated Jalali civil date.
    ///
    /// # Errors
    /// Returns an error for invalid fields, including Esfand 30 in common years.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, CalendarError> {
        Date::try_new_persian(year, month, day)
            .map(Self)
            .map_err(|_| CalendarError::InvalidDate)
    }

    /// Converts a Gregorian civil date without applying a time zone.
    ///
    /// # Errors
    /// Returns an error if the Gregorian date is invalid.
    pub fn from_gregorian(year: i32, month: u8, day: u8) -> Result<Self, CalendarError> {
        let date = Date::try_new_iso(year, month, day).map_err(|_| CalendarError::InvalidDate)?;
        Ok(Self(date.to_calendar(Persian)))
    }

    /// Converts an instant to its Jalali date in the clinic's IANA time zone.
    ///
    /// # Errors
    /// Returns an error for an out-of-range timestamp or an unknown zone.
    pub fn from_unix_seconds(seconds: i64, zone: &str) -> Result<Self, CalendarError> {
        let instant =
            Timestamp::from_second(seconds).map_err(|_| CalendarError::InvalidTimestamp)?;
        let zone = TimeZoneDatabase::bundled()
            .get(zone)
            .map_err(|_| CalendarError::UnknownTimeZone)?;
        let local = instant.to_zoned(zone).date();
        Self::from_gregorian(
            i32::from(local.year()),
            local.month().unsigned_abs(),
            local.day().unsigned_abs(),
        )
    }

    /// Returns the Jalali year, month and day.
    #[must_use]
    pub fn ymd(self) -> (i32, u8, u8) {
        (
            self.0.year().extended_year(),
            self.0.month().ordinal,
            self.0.day_of_month().0,
        )
    }

    /// Returns the Gregorian year, month and day.
    #[must_use]
    pub fn to_gregorian(self) -> (i32, u8, u8) {
        let date = self.0.to_calendar(Iso);
        (
            date.year().extended_year(),
            date.month().ordinal,
            date.day_of_month().0,
        )
    }

    /// Returns the Iranian Persian month name.
    #[must_use]
    pub fn month_name(self) -> &'static str {
        match self.0.month().ordinal {
            1 => "فروردین",
            2 => "اردیبهشت",
            3 => "خرداد",
            4 => "تیر",
            5 => "مرداد",
            6 => "شهریور",
            7 => "مهر",
            8 => "آبان",
            9 => "آذر",
            10 => "دی",
            11 => "بهمن",
            _ => "اسفند",
        }
    }

    /// Returns the calendar column, from Saturday (0) through Friday (6).
    #[must_use]
    pub fn weekday_index(self) -> u8 {
        (self.0.weekday() as u8 + 1) % 7
    }

    /// Returns the Persian weekday name.
    #[must_use]
    pub fn weekday_name(self) -> &'static str {
        match self.0.weekday() {
            Weekday::Saturday => "شنبه",
            Weekday::Sunday => "یک‌شنبه",
            Weekday::Monday => "دوشنبه",
            Weekday::Tuesday => "سه‌شنبه",
            Weekday::Wednesday => "چهارشنبه",
            Weekday::Thursday => "پنج‌شنبه",
            Weekday::Friday => "جمعه",
        }
    }
}

impl fmt::Display for JalaliDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, _, day) = self.ymd();
        write!(
            f,
            "{} {} {}",
            persian_digits(&day.to_string()),
            self.month_name(),
            persian_digits(&year.to_string())
        )
    }
}
