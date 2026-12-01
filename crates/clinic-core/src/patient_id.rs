use core::fmt::{self, Write as _};
use core::str::FromStr;
use thiserror::Error;

const BLOCK_SIZE: u64 = 100;
const PREFIX_RADIX: u64 = 26;

/// A public patient ID represented by its zero-based sequence number.
///
/// Display uses the canonical uppercase ASCII form. Parsing also accepts
/// Persian and Arabic-Indic decimal digits in the numeric suffix.
///
/// ```
/// use clinic_core::PatientId;
///
/// assert_eq!(PatientId::from_sequence(2600).to_string(), "AA1");
/// assert_eq!("AA۱".parse::<PatientId>(), Ok(PatientId::from_sequence(2600)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PatientId(u64);

/// A public patient ID could not be parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PatientIdError {
    /// The uppercase letter prefix or decimal suffix was malformed.
    #[error("invalid patient ID format")]
    InvalidFormat,
    /// The prefix or resulting sequence exceeds the supported integer range.
    #[error("patient ID sequence is outside the unsigned 64-bit range")]
    SequenceOverflow,
}

impl PatientId {
    /// Creates a public patient ID from a sequence allocated by the caller.
    #[must_use]
    pub const fn from_sequence(sequence: u64) -> Self {
        Self(sequence)
    }

    /// Returns the zero-based sequence represented by this ID.
    #[must_use]
    pub const fn sequence(self) -> u64 {
        self.0
    }
}

impl fmt::Display for PatientId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_prefix(formatter, self.0 / BLOCK_SIZE + 1)?;
        write!(formatter, "{}", self.0 % BLOCK_SIZE + 1)
    }
}

fn write_prefix(formatter: &mut fmt::Formatter<'_>, block: u64) -> fmt::Result {
    // Bijective digits are one-based. Decrement before dividing by the radix.
    let zero_based = block - 1;
    let parent = zero_based / PREFIX_RADIX;
    if parent > 0 {
        write_prefix(formatter, parent)?;
    }
    #[allow(
        clippy::cast_possible_truncation,
        reason = "The remainder modulo 26 is an ASCII alphabet offset."
    )]
    let letter = b'A' + (zero_based % PREFIX_RADIX) as u8;
    formatter.write_char(char::from(letter))
}

impl FromStr for PatientId {
    type Err = PatientIdError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut chars = input.chars().peekable();
        let mut block = 0_u64;
        while let Some(letter) = chars.next_if(char::is_ascii_uppercase) {
            let digit = u64::from(u32::from(letter) - u32::from('A') + 1);
            block = block
                .checked_mul(PREFIX_RADIX)
                .and_then(|value| value.checked_add(digit))
                .ok_or(PatientIdError::SequenceOverflow)?;
        }
        if block == 0 {
            return Err(PatientIdError::InvalidFormat);
        }

        let mut number = chars
            .next()
            .and_then(decimal_digit)
            .filter(|digit| *digit != 0)
            .ok_or(PatientIdError::InvalidFormat)?;
        for character in chars {
            let digit = decimal_digit(character).ok_or(PatientIdError::InvalidFormat)?;
            number = number * 10 + digit;
            if number > BLOCK_SIZE {
                return Err(PatientIdError::InvalidFormat);
            }
        }

        (block - 1)
            .checked_mul(BLOCK_SIZE)
            .and_then(|base| base.checked_add(number - 1))
            .map(Self)
            .ok_or(PatientIdError::SequenceOverflow)
    }
}

fn decimal_digit(character: char) -> Option<u64> {
    let zero = match character {
        '0'..='9' => '0',
        '۰'..='۹' => '۰',
        '٠'..='٩' => '٠',
        _ => return None,
    };
    Some(u64::from(u32::from(character) - u32::from(zero)))
}
