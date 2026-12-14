use super::ExactDecimal;
use crate::Error;
use serde_json::value::RawValue;

fn number(text: &str) -> Result<ExactDecimal, Error> {
    let raw: &RawValue = serde_json::from_str(text)?;
    ExactDecimal::from_raw_number(raw)
        .ok_or_else(|| Error::Invalid("numeric fixture required".into()))
}

#[test]
fn exported_decimal_bounds_preserve_integer_limits_and_fractional_precision() -> Result<(), Error> {
    for (source, expected) in [
        ("-9223372036854775808", "-9223372036854775808"),
        ("18446744073709551615", "18446744073709551615"),
        ("9007199254740993", "9007199254740993"),
        ("9007199254740993.1", "90071992547409931e-1"),
        ("-0.10000000000000000001", "-10000000000000000001e-20"),
        ("18446744073709551616", "18446744073709551616e0"),
    ] {
        let original = number(source)?;
        let output = original.to_raw_json_number()?.get().to_owned();
        assert_eq!(output, expected);
        assert_eq!(number(&output)?, original);
    }
    Ok(())
}

#[test]
fn exported_decimal_zero_and_scale_are_canonical_without_changing_value() -> Result<(), Error> {
    for (source, expected) in [
        ("-0.000e999999999999999999999999999", "0"),
        ("1.2300", "123e-2"),
        ("-120.00e2", "-12000"),
        ("0.0012300", "123e-5"),
        ("100000000000000000000000000000", "1e29"),
    ] {
        let original = number(source)?;
        let output = original.to_raw_json_number()?.get().to_owned();
        assert_eq!(output, expected);
        assert_eq!(number(&output)?, original);
    }
    Ok(())
}

#[test]
fn exported_decimal_huge_exponents_never_expand_into_zero_buffers() -> Result<(), Error> {
    for sign in ["", "-"] {
        for exponent_sign in ["", "-"] {
            let source = format!("{sign}1e{exponent_sign}{}", "9".repeat(512));
            let original = number(&source)?;
            let output = original.to_raw_json_number()?.get().to_owned();
            assert_eq!(output, source);
            assert_eq!(number(&output)?, original);
        }
    }
    Ok(())
}

#[test]
fn exported_decimal_roundtrips_signed_scaled_coefficients() -> Result<(), Error> {
    for coefficient in [-123456789_i64, -1, 0, 1, 123456789] {
        for exponent in [-400, -30, -1, 0, 1, 30, 400] {
            let source = format!("{coefficient}e{exponent}");
            let original = number(&source)?;
            let output = original.to_raw_json_number()?.get().to_owned();
            assert_eq!(number(&output)?, original);
            assert!(output.len() < 40);
        }
    }
    Ok(())
}

#[test]
fn exported_decimal_embeds_as_a_number_without_quotes_or_float_conversion() -> Result<(), Error> {
    #[derive(serde::Serialize)]
    struct Bounds {
        minimum: Box<RawValue>,
        maximum: Box<RawValue>,
    }
    let bounds = Bounds {
        minimum: number("0.10000000000000000001")?.to_raw_json_number()?,
        maximum: number("9007199254740993.1")?.to_raw_json_number()?,
    };
    assert_eq!(
        serde_json::to_string(&bounds)?,
        r#"{"minimum":10000000000000000001e-20,"maximum":90071992547409931e-1}"#
    );
    Ok(())
}
