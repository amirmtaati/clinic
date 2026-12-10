use core::{fmt, num::NonZeroU64, str::FromStr};

use clinic_i18n::ascii_digit;
use thiserror::Error;

/// The supplied identifier is malformed or exceeds the supported counter range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RecordIdError {
    /// The prefix, digits, padding, or counter value is invalid.
    #[error("invalid record identifier")]
    InvalidFormat,
    /// The counter exceeds the unsigned 64-bit range.
    #[error("record identifier counter overflow")]
    Overflow,
}

fn parse_counter(input: &str, prefix: &str) -> Result<NonZeroU64, RecordIdError> {
    let suffix = input
        .strip_prefix(prefix)
        .ok_or(RecordIdError::InvalidFormat)?;
    let mut value = 0_u64;
    let mut width = 0;
    let mut padded = false;
    for character in suffix.chars() {
        let digit = ascii_digit(character)
            .and_then(|c| c.to_digit(10))
            .ok_or(RecordIdError::InvalidFormat)?;
        if width == 0 {
            padded = digit == 0;
        }
        width += 1;
        if padded && width > 6 {
            return Err(RecordIdError::InvalidFormat);
        }
        value = value
            .checked_mul(10)
            .and_then(|n| n.checked_add(u64::from(digit)))
            .ok_or(RecordIdError::Overflow)?;
    }
    if width < 6 {
        return Err(RecordIdError::InvalidFormat);
    }
    NonZeroU64::new(value).ok_or(RecordIdError::InvalidFormat)
}

macro_rules! record_id {
    ($name:ident, $prefix:literal, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(NonZeroU64);

        impl $name {
            /// Constructs an ID from its one-based counter.
            #[must_use]
            pub const fn from_counter(counter: NonZeroU64) -> Self {
                Self(counter)
            }

            /// Returns the one-based counter.
            #[must_use]
            pub const fn counter(self) -> NonZeroU64 {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, concat!($prefix, "{:06}"), self.0)
            }
        }

        impl FromStr for $name {
            type Err = RecordIdError;

            fn from_str(input: &str) -> Result<Self, Self::Err> {
                parse_counter(input, $prefix).map(Self)
            }
        }
    };
}

record_id!(
    VisitId,
    "V-",
    "A public visit identifier such as `V-000123`."
);
record_id!(BillId, "B-", "A public bill identifier such as `B-000456`.");
record_id!(
    PaymentId,
    "P-",
    "A public payment identifier such as `P-000789`."
);
