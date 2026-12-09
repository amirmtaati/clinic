use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// Maps Latin, Persian and Arabic-Indic decimal digits to their ASCII digit.
#[must_use]
pub fn ascii_digit(character: char) -> Option<char> {
    let zero = match character {
        '0'..='9' => return Some(character),
        '۰'..='۹' => '۰',
        '٠'..='٩' => '٠',
        _ => return None,
    };
    char::from_digit(u32::from(character) - u32::from(zero), 10)
}

fn normalize_char(character: char) -> char {
    match character {
        'ي' => 'ی',
        'ك' => 'ک',
        _ => ascii_digit(character).unwrap_or(character),
    }
}

/// Trims a patient text field and normalizes letters and digits for storage.
/// Preserves internal whitespace, combining marks, and Persian half-spaces.
#[must_use]
pub fn normalize_input(input: &str) -> String {
    input.trim().chars().map(normalize_char).collect()
}

/// Produces a derived search key insensitive to diacritics and half-spaces.
#[must_use]
pub fn search_key(input: &str) -> String {
    input
        .trim()
        .chars()
        .map(normalize_char)
        .nfd()
        .filter(|&ch| ch != '\u{200c}' && !is_combining_mark(ch))
        .collect()
}
