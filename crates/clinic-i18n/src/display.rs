use crate::ascii_digit;

/// Display unit for amounts stored in integer Rials.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrencyUnit {
    /// One display unit per stored Rial.
    Rial,
    /// Ten stored Rials per displayed Toman.
    Toman,
}

fn persian_digit(ch: char) -> char {
    ascii_digit(ch)
        .and_then(|ascii| char::from_u32(u32::from('۰') + u32::from(ascii) - u32::from('0')))
        .unwrap_or(ch)
}

/// Localizes digits while preserving punctuation, identifier padding and other text.
#[must_use]
pub fn persian_digits(input: &str) -> String {
    input.chars().map(persian_digit).collect()
}

fn grouped(magnitude: u64, negative: bool) -> String {
    let ascii = magnitude.to_string();
    let mut output = String::new();
    if negative {
        output.push('−');
    }
    for (i, digit) in ascii.char_indices() {
        if i > 0 && (ascii.len() - i).is_multiple_of(3) {
            output.push('٬');
        }
        output.push(persian_digit(digit));
    }
    output
}

/// Formats a signed integer with Persian digits and thousands separators.
#[must_use]
pub fn format_integer(value: i64) -> String {
    grouped(value.unsigned_abs(), value < 0)
}

/// Displays whole Rials in the chosen unit, preserving a fractional Toman exactly.
#[must_use]
pub fn format_currency(rials: i64, unit: CurrencyUnit) -> String {
    match unit {
        CurrencyUnit::Rial => format!("{} ریال", format_integer(rials)),
        CurrencyUnit::Toman => {
            let magnitude = rials.unsigned_abs();
            let mut amount = grouped(magnitude / 10, rials < 0);
            let tenths = magnitude % 10;
            if tenths != 0 {
                amount.push('٫');
                amount.push_str(&persian_digits(&tenths.to_string()));
            }
            amount.push_str(" تومان");
            amount
        }
    }
}
