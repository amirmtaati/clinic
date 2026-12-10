use clinic_i18n::{
    format_currency, format_integer, persian_digits,
    CurrencyUnit::{Rial, Toman},
};

#[test]
fn formats_digits_without_grouping_identifiers() {
    assert_eq!(persian_digits("A-001٢۳"), "A-۰۰۱۲۳");
    assert_eq!(format_integer(0), "۰");
    assert_eq!(format_integer(999), "۹۹۹");
    assert_eq!(format_integer(1000), "۱٬۰۰۰");
    assert_eq!(format_integer(i64::MIN), "−۹٬۲۲۳٬۳۷۲٬۰۳۶٬۸۵۴٬۷۷۵٬۸۰۸");
}

#[test]
fn currency_is_exact_over_the_entire_signed_rial_range() {
    assert_eq!(format_currency(123_456, Rial), "۱۲۳٬۴۵۶ ریال");
    assert_eq!(format_currency(123_456, Toman), "۱۲٬۳۴۵٫۶ تومان");
    assert_eq!(format_currency(-1, Toman), "−۰٫۱ تومان");
    assert_eq!(format_currency(0, Toman), "۰ تومان");
    assert_eq!(format_currency(10000, Toman), "۱٬۰۰۰ تومان");
    assert_eq!(
        format_currency(i64::MAX, Toman),
        "۹۲۲٬۳۳۷٬۲۰۳٬۶۸۵٬۴۷۷٬۵۸۰٫۷ تومان"
    );
    assert_eq!(
        format_currency(i64::MIN, Toman),
        "−۹۲۲٬۳۳۷٬۲۰۳٬۶۸۵٬۴۷۷٬۵۸۰٫۸ تومان"
    );
}
