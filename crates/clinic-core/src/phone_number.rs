use clinic_i18n::ascii_digit;
use core::{fmt, str::FromStr};
use thiserror::Error;

/// An Iranian mobile number, printed in ASCII E.164 format.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PhoneNumber(String);

/// A mobile number did not match the local or international format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid Iranian mobile number")]
pub struct PhoneNumberError;

impl FromStr for PhoneNumber {
    type Err = PhoneNumberError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (digits, prefix) = input
            .strip_prefix('+')
            .map_or((input, "0"), |rest| (rest, "98"));
        let mut chars = digits.chars().map(ascii_digit);
        for expected in prefix.chars().chain(['9']) {
            if chars.next() != Some(Some(expected)) {
                return Err(PhoneNumberError);
            }
        }
        let mut national = String::from("9");
        for _ in 0..9 {
            national.push(chars.next().flatten().ok_or(PhoneNumberError)?);
        }
        if chars.next().is_some() {
            return Err(PhoneNumberError);
        }
        Ok(Self(national))
    }
}

impl PhoneNumber {
    /// Returns eleven ASCII digits including the local trunk prefix.
    #[must_use]
    pub fn local_digits(&self) -> String {
        format!("0{}", self.0)
    }
}

impl fmt::Display for PhoneNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "+98{}", self.0)
    }
}

impl fmt::Debug for PhoneNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PhoneNumber([redacted])")
    }
}
