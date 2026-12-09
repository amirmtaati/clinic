use clinic_i18n::ascii_digit;
use core::{fmt, str::FromStr};
use thiserror::Error;

/// A checksum-validated ten-digit Iranian national identifier.
/// Its canonical ASCII spelling preserves leading zeroes.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct CodeMelli(String);

/// Failure to parse a national identifier, without retaining its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CodeMelliError {
    /// The input must consist of exactly ten supported digits.
    #[error("invalid national identifier format")]
    InvalidFormat,
    /// The ten digits cannot all be equal.
    #[error("repeated national identifier digit")]
    RepeatedDigit,
    /// The final digit does not match the weighted checksum.
    #[error("invalid national identifier checksum")]
    InvalidChecksum,
}

impl FromStr for CodeMelli {
    type Err = CodeMelliError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut digits = [0_u8; 10];
        let mut chars = input.chars();
        for digit in &mut digits {
            let ascii = chars
                .next()
                .and_then(ascii_digit)
                .ok_or(CodeMelliError::InvalidFormat)?;
            *digit = ascii as u8 - b'0';
        }
        if chars.next().is_some() {
            return Err(CodeMelliError::InvalidFormat);
        }
        let [first, .., check] = digits;
        if digits.iter().all(|&digit| digit == first) {
            return Err(CodeMelliError::RepeatedDigit);
        }
        let sum: u16 = digits
            .iter()
            .zip((2_u16..=10).rev())
            .map(|(&digit, weight)| u16::from(digit) * weight)
            .sum();
        let remainder = sum % 11;
        let expected = if remainder < 2 {
            remainder
        } else {
            11 - remainder
        };
        if u16::from(check) != expected {
            return Err(CodeMelliError::InvalidChecksum);
        }
        Ok(Self(digits.map(|d| char::from(b'0' + d)).iter().collect()))
    }
}

impl fmt::Display for CodeMelli {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for CodeMelli {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CodeMelli([redacted])")
    }
}
