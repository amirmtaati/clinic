use clinic_core::{CodeMelli, CodeMelliError, PhoneNumber, PhoneNumberError};

#[test]
fn accepts_all_checksum_branches_and_preserves_leading_zeroes() {
    for (input, canonical) in [
        ("۰۰١234۵۶۶۰", "0012345660"), // remainder 0
        ("0012345611", "0012345611"), // remainder 1
        ("٠٠١٢٣٤٥٦٧٩", "0012345679"), // remainder 2
        ("0012345601", "0012345601"), // remainder 10
    ] {
        assert_eq!(
            input.parse::<CodeMelli>().map(|v| v.to_string()),
            Ok(canonical.to_owned())
        );
    }
}

#[test]
fn rejects_malformed_or_invalid_code_melli() {
    for input in [
        "",
        "012345678",
        "00123456790",
        "001234567X",
        " 012345679",
        "001234567９",
    ] {
        assert_eq!(
            input.parse::<CodeMelli>(),
            Err(CodeMelliError::InvalidFormat)
        );
    }
    for digit in '0'..='9' {
        assert_eq!(
            digit.to_string().repeat(10).parse::<CodeMelli>(),
            Err(CodeMelliError::RepeatedDigit)
        );
    }
    for input in ["0012345661", "0012345612", "0012345672"] {
        assert_eq!(
            input.parse::<CodeMelli>(),
            Err(CodeMelliError::InvalidChecksum)
        );
    }
}

#[test]
fn mobile_formats_converge_and_round_trip() -> Result<(), PhoneNumberError> {
    for input in ["۰۹۱۲۳۴۵۶۷۸۹", "+۹٨9١2۳۴۵۶۷۸۹", "+989123456789"] {
        let phone = input.parse::<PhoneNumber>()?;
        assert_eq!(phone.to_string(), "+989123456789");
        assert_eq!(phone.local_digits(), "09123456789");
        assert_eq!(phone.local_digits().parse(), Ok(phone));
    }
    Ok(())
}

#[test]
fn rejects_nonmobile_numbers_and_malformed_prefixes() {
    for input in [
        "",
        "02123456789",
        "0912345678",
        "091234567890",
        "+9809123456789",
        "+979123456789",
        "+982123456789",
        "09123A56789",
        "0912345678９",
        "0912-3456789",
    ] {
        assert!(input.parse::<PhoneNumber>().is_err(), "{input}");
    }
}

#[test]
fn patient_identifiers_are_redacted_in_debug_output() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        format!("{:?}", "0012345660".parse::<CodeMelli>()?),
        "CodeMelli([redacted])"
    );
    assert_eq!(
        format!("{:?}", "09123456789".parse::<PhoneNumber>()?),
        "PhoneNumber([redacted])"
    );
    Ok(())
}
