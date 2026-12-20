//! Pure visit, billing, inventory and cash-basis rules.
use crate::Money;

/// Whether an appointment may change state.
#[must_use]
pub fn transition(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("scheduled", "checked_in" | "no_show" | "cancelled")
            | ("checked_in", "in_progress")
            | ("in_progress", "completed")
    )
}

/// Compute subtotal and due amount for an issued bill, rejecting invalid lines.
#[must_use]
pub fn bill(lines: &[(Money, i64)], discount: Money) -> Option<(Money, Money)> {
    if lines.is_empty() || discount < Money::ZERO {
        return None;
    }
    let subtotal = lines.iter().try_fold(Money::ZERO, |total, (price, n)| {
        if *n <= 0 || *price < Money::ZERO {
            return None;
        }
        total.checked_add(price.checked_mul(*n).ok()?).ok()
    })?;
    (discount <= subtotal).then_some((subtotal, subtotal.checked_sub(discount).ok()?))
}

/// Reject zero payments and overpayment.
#[must_use]
pub fn can_pay(due: Money, paid: Money, amount: Money) -> bool {
    amount > Money::ZERO
        && paid >= Money::ZERO
        && paid.checked_add(amount).is_ok_and(|sum| sum <= due)
}

/// Cash expenses and net profit. Consumption is not a second cash expense.
#[must_use]
pub fn cash(collected: Money, purchases: Money, expenses: Money) -> Option<(Money, Money)> {
    let operating = purchases.checked_add(expenses).ok()?;
    Some((operating, collected.checked_sub(operating).ok()?))
}

/// Ledger position immediately after a movement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stock {
    /// Whole units on hand.
    pub quantity: i64,
    /// Carrying value of positive stock.
    pub value: Money,
    /// Last known rounded cost for adjustments when out of stock.
    pub unit: Money,
}
impl Default for Stock {
    fn default() -> Self {
        Self {
            quantity: 0,
            value: Money::ZERO,
            unit: Money::ZERO,
        }
    }
}

fn portion(total: Money, part: i64, whole: i64) -> Option<Money> {
    let product = i128::from(total.rials()) * i128::from(part);
    let divisor = i128::from(whole);
    i64::try_from((product + divisor / 2).checked_div(divisor)?)
        .ok()
        .map(Money::from_rials)
}

impl Stock {
    /// Apply a purchase or signed movement. Returns new position and absolute cost.
    #[must_use]
    pub fn apply(
        self,
        delta: i64,
        purchase: Option<Money>,
        allow_negative: bool,
    ) -> Option<(Self, Money)> {
        let quantity = self.quantity.checked_add(delta)?;
        if delta == 0 || (delta < 0 && quantity < 0 && !allow_negative) {
            return None;
        }
        let on_hand = self.quantity.max(0);
        let (value, cost, prior) = if let Some(total) = purchase {
            if delta <= 0 || total < Money::ZERO {
                return None;
            }
            let added = portion(total, quantity.max(0).min(delta), delta)?;
            (
                self.value.checked_add(added).ok()?,
                total,
                portion(total, 1, delta)?,
            )
        } else if delta > 0 {
            let cost = self.unit.checked_mul(delta).ok()?;
            let added = self.unit.checked_mul(quantity.max(0) - on_hand).ok()?;
            (self.value.checked_add(added).ok()?, cost, self.unit)
        } else {
            let used = delta.checked_neg()?;
            let taken = portion(self.value, used.min(on_hand), on_hand.max(1))?;
            let deficit = self.unit.checked_mul((used - on_hand).max(0)).ok()?;
            (
                self.value.checked_sub(taken).ok()?,
                taken.checked_add(deficit).ok()?,
                self.unit,
            )
        };
        let unit = if quantity > 0 {
            portion(value, 1, quantity)?
        } else {
            prior
        };
        Some((
            Self {
                quantity,
                value,
                unit,
            },
            cost,
        ))
    }
}
