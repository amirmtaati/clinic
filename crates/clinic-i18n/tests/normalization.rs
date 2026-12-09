use clinic_i18n::{normalize_input, search_key};

#[test]
fn preserves_spelling_marks_and_half_spaces_in_stored_text() {
    let source = "  علي‌كِيان ۰۱٢3  ";
    let stored = "علی‌کِیان 0123";
    assert_eq!(normalize_input(source), stored);
    assert_eq!(normalize_input(stored), stored);
    assert_eq!(search_key(source), search_key("علیکیان 0123"));
    assert_eq!(search_key(stored), "علیکیان 0123");
}

#[test]
fn insensitive_to_digit_scripts_and_composed_or_decomposed_accents() {
    assert_eq!(
        normalize_input("۰۱۲۳۴۵۶۷۸۹ ٠١٢٣٤٥٦٧٨٩"),
        "0123456789 0123456789"
    );
    assert_eq!(search_key("René"), search_key("Rene\u{301}"));
    assert_eq!(search_key("René"), "Rene");
}
