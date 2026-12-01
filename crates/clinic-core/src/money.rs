use thiserror::Error;

/// A signed amount in whole Iranian rials.
///
/// Use checked operations to detect results outside the storage range.
/// Operations requiring non-negative amounts must impose that constraint
/// separately.
///
/// ```
/// use clinic_core::Money;
///
/// let unit_price = Money::from_rials(250_000);
/// assert_eq!(unit_price.checked_mul(3), Ok(Money::from_rials(750_000)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(i64);

/// An arithmetic result fell outside the signed 64-bit rial range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("amount is outside the signed 64-bit rial range")]
pub struct MoneyOverflow;

impl Money {
    /// An amount of zero rials.
    pub const ZERO: Self = Self(0);

    /// Wraps an integer amount in rials without a unit conversion.
    #[must_use]
    pub const fn from_rials(rials: i64) -> Self {
        Self(rials)
    }

    /// Returns the integer amount in rials for storage or formatting.
    #[must_use]
    pub const fn rials(self) -> i64 {
        self.0
    }

    /// Adds two amounts in rials.
    ///
    /// # Errors
    /// Returns [`MoneyOverflow`] when the sum cannot be stored as an `i64`.
    pub fn checked_add(self, other: Self) -> Result<Self, MoneyOverflow> {
        self.0.checked_add(other.0).map(Self).ok_or(MoneyOverflow)
    }

    /// Subtracts another amount in rials.
    ///
    /// # Errors
    /// Returns [`MoneyOverflow`] when the difference cannot be stored as an `i64`.
    pub fn checked_sub(self, other: Self) -> Result<Self, MoneyOverflow> {
        self.0.checked_sub(other.0).map(Self).ok_or(MoneyOverflow)
    }

    /// Multiplies the amount by an integer factor.
    ///
    /// # Errors
    /// Returns [`MoneyOverflow`] when the product cannot be stored as an `i64`.
    pub fn checked_mul(self, factor: i64) -> Result<Self, MoneyOverflow> {
        self.0.checked_mul(factor).map(Self).ok_or(MoneyOverflow)
    }
}
