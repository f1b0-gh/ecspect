use ecspect_core::json_number::ExactDecimal;
use serde_json::value::RawValue;
use std::{
    cmp::Ordering,
    collections::{BTreeSet, HashSet},
    error::Error,
    io,
};

fn number(text: &str) -> Result<ExactDecimal, Box<dyn Error>> {
    let raw: &RawValue = serde_json::from_str(text)?;
    ExactDecimal::from_raw_number(raw)
        .ok_or_else(|| io::Error::other(format!("expected a number: {text}")).into())
}

#[test]
fn signed_and_unsigned_bounds_use_original_decimal_values() -> Result<(), Box<dyn Error>> {
    for (text, signed, unsigned) in [
        ("-9223372036854775808", Some(i64::MIN), None),
        ("-9223372036854775808.0", Some(i64::MIN), None),
        ("-92233720368547758080e-1", Some(i64::MIN), None),
        ("-9223372036854775809", None, None),
        ("-9223372036854775809.0", None, None),
        ("-92233720368547758090e-1", None, None),
        ("9223372036854775807", Some(i64::MAX), Some(i64::MAX as u64)),
        (
            "9223372036854775807.0",
            Some(i64::MAX),
            Some(i64::MAX as u64),
        ),
        (
            "92233720368547758070e-1",
            Some(i64::MAX),
            Some(i64::MAX as u64),
        ),
        ("9223372036854775808", None, Some(9223372036854775808)),
        ("9223372036854775808.0", None, Some(9223372036854775808)),
        ("92233720368547758080e-1", None, Some(9223372036854775808)),
        ("18446744073709551615", None, Some(u64::MAX)),
        ("18446744073709551615.0", None, Some(u64::MAX)),
        ("184467440737095516150e-1", None, Some(u64::MAX)),
        ("18446744073709551616", None, None),
        ("18446744073709551616.0", None, None),
        ("184467440737095516160e-1", None, None),
        ("1.0000000000000001", None, None),
        ("-1.0000000000000001", None, None),
        ("1e-400", None, None),
        ("9007199254740993.1", None, None),
        (
            "9007199254740993.0",
            Some(9007199254740993),
            Some(9007199254740993),
        ),
    ] {
        let value = number(text)?;
        assert_eq!(value.as_i64(), signed, "signed {text}");
        assert_eq!(value.as_u64(), unsigned, "unsigned {text}");
    }
    Ok(())
}

#[test]
fn integer_magnitudes_are_exact_and_bounded() -> Result<(), Box<dyn Error>> {
    for text in [
        "340282366920938463463374607431768211455",
        "-340282366920938463463374607431768211455.0",
        "3402823669209384634633746074317682114550e-1",
    ] {
        assert_eq!(number(text)?.as_u128_magnitude(), Some(u128::MAX), "{text}");
    }
    for text in [
        "340282366920938463463374607431768211456",
        "-340282366920938463463374607431768211456.0",
        "3402823669209384634633746074317682114560e-1",
        "0.01",
    ] {
        assert_eq!(number(text)?.as_u128_magnitude(), None, "{text}");
    }
    assert_eq!(
        number("100000000000000000000000000000000000000")?.as_u128_magnitude(),
        Some(10_u128.pow(38))
    );
    Ok(())
}

#[test]
fn huge_written_exponents_do_not_expand_the_value() -> Result<(), Box<dyn Error>> {
    let exponent = "9".repeat(256);
    let huge = number(&format!("1e{exponent}"))?;
    let tiny = number(&format!("1e-{exponent}"))?;
    assert!(huge.is_integer());
    assert!(!tiny.is_integer());
    for value in [&huge, &tiny] {
        assert_eq!(value.as_i64(), None);
        assert_eq!(value.as_u64(), None);
        assert_eq!(value.as_u128_magnitude(), None);
    }
    assert!(tiny < number("1e-400")?);
    assert!(huge > number("1e400")?);
    assert!(number(&format!("10e{exponent}"))? > huge);
    assert_eq!(number("1.2300e+0004")?, number("12300")?);
    Ok(())
}

#[test]
fn long_written_coefficients_keep_zero_cancellation_and_virtual_ordering()
-> Result<(), Box<dyn Error>> {
    let zeros = "0".repeat(1024);
    assert_eq!(number(&format!("1{zeros}e-1024"))?, number("1")?);
    assert_eq!(number(&format!("1.{zeros}"))?, number("1")?);
    assert_eq!(number(&format!("0.{zeros}1"))?, number("1e-1025")?);
    let low = number(&format!("1{zeros}1"))?;
    let high = number(&format!("1{zeros}2"))?;
    assert!(low < high);
    assert!(low > number("1e1025")?);
    assert_eq!(low.as_u128_magnitude(), None);
    Ok(())
}

#[test]
fn every_signed_zero_has_one_integer_identity() -> Result<(), Box<dyn Error>> {
    let zero = number("0")?;
    for text in [
        "0",
        "-0",
        "0.0000",
        "-0.000e-400",
        "0e400",
        "-0e+999999999999999999999999999999999999999999",
    ] {
        let value = number(text)?;
        assert!(value.is_integer(), "{text}");
        assert_eq!(value.as_i64(), Some(0), "{text}");
        assert_eq!(value.as_u64(), Some(0), "{text}");
        assert_eq!(value.as_u128_magnitude(), Some(0), "{text}");
        assert_eq!(value, zero, "{text}");
        assert_eq!(value.cmp(&zero), Ordering::Equal, "{text}");
    }
    Ok(())
}

#[test]
// Only the arithmetic cache is mutable; Eq, Hash and Ord use immutable
// canonical sign/digits/scale. These sets exercise that cache-independent identity.
#[allow(clippy::mutable_key_type)]
fn equality_and_ordering_compare_values_without_rounding() -> Result<(), Box<dyn Error>> {
    for (left, right) in [
        ("1", "1.0"),
        ("100e-2", "1e0"),
        ("-1200", "-1.20e3"),
        ("1e-400", "10e-401"),
    ] {
        let left = number(left)?;
        let right = number(right)?;
        assert_eq!(left, right);
        assert_eq!(left.cmp(&right), Ordering::Equal);
    }
    let ascending = [
        "-1e400",
        "-9223372036854775809",
        "-9223372036854775808",
        "-1.0000000000000001",
        "-1",
        "-1e-400",
        "-0",
        "1e-400",
        "1",
        "1.0000000000000001",
        "1.0000000000000002",
        "1.01",
        "1.1",
        "9.99",
        "10",
        "9007199254740993",
        "9007199254740993.1",
        "1e400",
    ];
    for (i, text) in ascending.iter().enumerate() {
        for right in &ascending[i + 1..] {
            let left = number(text)?;
            let right = number(right)?;
            assert_eq!(left.cmp(&right), Ordering::Less, "{text}");
            assert_eq!(right.cmp(&left), Ordering::Greater, "{text}");
        }
    }
    let set: BTreeSet<_> = [number("1")?, number("1.0")?, number("1.0000000000000001")?]
        .into_iter()
        .collect();
    assert_eq!(set.len(), 2);
    let cached = number("1.00")?;
    assert!(cached.is_multiple_of(&number("0.5")?));
    let set: HashSet<_> = [cached].into_iter().collect();
    assert!(set.contains(&number("100e-2")?));
    Ok(())
}

#[test]
fn divisibility_uses_exact_coefficients_and_positive_divisors() -> Result<(), Box<dyn Error>> {
    for (value, divisor, expected) in [
        ("0", "7", true),
        ("-0", "0.01", true),
        ("6", "3", true),
        ("-6", "3", true),
        ("7", "3", false),
        ("-7", "3", false),
        ("0.3", "0.1", true),
        ("0.31", "0.1", false),
        ("0.3", "0.2", false),
        ("1", "0.00001", true),
        ("0.1", "1", false),
        ("1.0000000000000001", "1", false),
        ("1e-400", "1", false),
        ("1e-400", "1e-400", true),
        ("15", "0.6", true),
        ("15", "0.7", false),
        ("21e400", "7", true),
        ("1e400", "7", false),
        ("1e400", "8", true),
        (
            "123456789123456789123456789",
            "123456789123456789123456789",
            true,
        ),
        ("0", "0", false),
        ("1", "0", false),
        ("6", "-0", false),
        ("0", "-1", false),
        ("6", "-3", false),
    ] {
        assert_eq!(
            number(value)?.is_multiple_of(&number(divisor)?),
            expected,
            "{value} / {divisor}"
        );
    }
    let exponent = "9".repeat(256);
    for (value, divisor, expected) in [
        (format!("1e{exponent}"), "2".to_string(), true),
        (format!("1e{exponent}"), "3".to_string(), false),
        (format!("3e{exponent}"), "3".to_string(), true),
        (format!("1e-{exponent}"), "1".to_string(), false),
        (format!("0e-{exponent}"), format!("7e{exponent}"), true),
        (format!("7e{exponent}"), format!("7e{exponent}"), true),
    ] {
        assert_eq!(
            number(&value)?.is_multiple_of(&number(&divisor)?),
            expected,
            "{value} / {divisor}"
        );
    }
    Ok(())
}

#[test]
fn nonnumeric_raw_values_cannot_become_decimal_facts() -> Result<(), Box<dyn Error>> {
    for text in [
        "null",
        "true",
        "false",
        "\"1\"",
        "[]",
        "[1]",
        "{}",
        r#"{"$serde_json::private::Number":"1"}"#,
    ] {
        let raw: &RawValue = serde_json::from_str(text)?;
        assert!(ExactDecimal::from_raw_number(raw).is_none(), "{text}");
    }
    assert_eq!(number(" \n 1.0 \t ")?, number("1")?);
    Ok(())
}
