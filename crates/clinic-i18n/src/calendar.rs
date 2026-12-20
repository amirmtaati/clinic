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

impl JalaliDate {
    fn civil(self) -> Result<jiff::civil::Date, CalendarError> {
        let (y, m, d) = self.to_gregorian();
        jiff::civil::Date::new(
            i16::try_from(y).map_err(|_| CalendarError::InvalidDate)?,
            i8::try_from(m).map_err(|_| CalendarError::InvalidDate)?,
            i8::try_from(d).map_err(|_| CalendarError::InvalidDate)?,
        )
        .map_err(|_| CalendarError::InvalidDate)
    }

    /// Convert a wall time in Tehran to UTC seconds with IANA transition rules.
    ///
    /// # Errors
    /// Rejects unsupported dates and minutes outside a day.
    pub fn at_minute(self, minute: u16) -> Result<i64, CalendarError> {
        if minute >= 1440 {
            return Err(CalendarError::InvalidDate);
        }
        let zone = TimeZoneDatabase::bundled()
            .get(TEHRAN_TIME_ZONE)
            .map_err(|_| CalendarError::UnknownTimeZone)?;
        let time = jiff::civil::Time::new(
            i8::try_from(minute / 60).map_err(|_| CalendarError::InvalidDate)?,
            i8::try_from(minute % 60).map_err(|_| CalendarError::InvalidDate)?,
            0,
            0,
        )
        .map_err(|_| CalendarError::InvalidDate)?;
        self.civil()?
            .to_datetime(time)
            .to_zoned(zone)
            .map(|z| z.timestamp().as_second())
            .map_err(|_| CalendarError::InvalidTimestamp)
    }

    /// First day of the next local day, Saturday-first week, month, quarter or year.
    ///
    /// # Errors
    /// Rejects unknown periods and unsupported dates.
    pub fn next_boundary(self, unit: &str) -> Result<Self, CalendarError> {
        use jiff::ToSpan;
        let (y, m, _) = self.ymd();
        let month = match unit {
            "month" => m + 1,
            "quarter" => (m - 1) / 3 * 3 + 4,
            "year" => 13,
            "day" | "week" => {
                let days = if unit == "day" {
                    1
                } else {
                    7 - self.weekday_index()
                };
                let date = self
                    .civil()?
                    .checked_add(i64::from(days).days())
                    .map_err(|_| CalendarError::InvalidDate)?;
                return Self::from_gregorian(
                    i32::from(date.year()),
                    date.month().unsigned_abs(),
                    date.day().unsigned_abs(),
                );
            }
            _ => return Err(CalendarError::InvalidDate),
        };
        if month > 12 {
            Self::new(y.checked_add(1).ok_or(CalendarError::InvalidDate)?, 1, 1)
        } else {
            Self::new(y, month, 1)
        }
    }
}
