#![cfg(feature = "analytics")]
use ecspect_core::{
    Error,
    raw_document::{Limits, RawDocument},
};
use ecspect_sdk_core::parquet_native::numbers;
use numbers::{NumberKind, NumericCell, PhysicalNumber};

fn roundtrip(kind: &str, token: &str) -> Result<NumericCell, Error> {
    let kind = NumberKind::from_native(kind)?;
    let document = RawDocument::parse(token.as_bytes())?;
    let cell = kind.encode(document.root())?;
    assert_eq!(kind.decode(&cell)?, token);
    Ok(cell)
}

#[test]
fn signed_domains_use_exact_integers_and_retain_noncanonical_tokens() -> Result<(), Error> {
    for (kind, min, max, below, above) in [
        ("byte", "-128", "127", "-129", "128"),
        ("short", "-32768", "32767", "-32769", "32768"),
        (
            "integer",
            "-2147483648",
            "2147483647",
            "-2147483649",
            "2147483648",
        ),
        (
            "long",
            "-9223372036854775808",
            "9223372036854775807",
            "-9223372036854775809",
            "9223372036854775808",
        ),
    ] {
        for token in [min, max, "0"] {
            let cell = roundtrip(kind, token)?;
            assert!(matches!(cell.value, PhysicalNumber::Signed(_)));
            assert!(cell.token.is_none());
        }
        for token in [below, above, "1.5", "null", "\"42\"", "true"] {
            let document = RawDocument::parse(token.as_bytes())?;
            assert!(
                NumberKind::from_native(kind)?
                    .encode(document.root())
                    .is_err()
            );
        }
    }
    for token in [
        "9.007199254740993e15",
        "9223372036854775807.0",
        "-0",
        "1e+2",
    ] {
        let cell = roundtrip("long", token)?;
        assert_eq!(cell.token.as_deref(), Some(token));
    }
    let large = roundtrip("long", "9.007199254740993e15")?;
    assert!(matches!(
        large.value,
        PhysicalNumber::Signed(9_007_199_254_740_993)
    ));
    Ok(())
}

#[test]
fn unsigned_values_fit_an_exact_signed_decimal20_coefficient() -> Result<(), Error> {
    let cell = roundtrip("unsigned_long", "18446744073709551615")?;
    assert!(matches!(
        cell.value,
        PhysicalNumber::UnsignedDecimal(18_446_744_073_709_551_615)
    ));
    assert!(cell.token.is_none());
    roundtrip("unsigned_long", "1.8446744073709551615e19")?;
    roundtrip("unsigned_long", "-0")?;
    for token in ["-1", "18446744073709551616", "1.5"] {
        let document = RawDocument::parse(token.as_bytes())?;
        assert!(NumberKind::UnsignedLong.encode(document.root()).is_err());
    }
    for coefficient in [-1, 18_446_744_073_709_551_616] {
        assert!(
            NumberKind::UnsignedLong
                .decode(&NumericCell {
                    value: PhysicalNumber::UnsignedDecimal(coefficient),
                    token: None
                })
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn all_decimal_kinds_preserve_exact_spelling_overflow_and_underflow() -> Result<(), Error> {
    for kind in ["double", "float", "half_float", "scaled_float"] {
        for token in [
            "0",
            "-0",
            "0.1",
            "1.0",
            "-0.0",
            "9007199254740993.1",
            "1e400",
            "1e-400",
            "0e999999",
        ] {
            roundtrip(kind, token)?;
        }
        let overflow = roundtrip(kind, "1e400")?;
        assert!(matches!(overflow.value, PhysicalNumber::Approximate(None)));
        assert_eq!(overflow.token.as_deref(), Some("1e400"));
        let rounded = roundtrip(kind, "9007199254740993.1")?;
        assert_eq!(rounded.token.as_deref(), Some("9007199254740993.1"));
        let ordinary = roundtrip(kind, "0.1")?;
        // Exact floating tokens must not depend on a reader's display algorithm.
        assert_eq!(ordinary.token.as_deref(), Some("0.1"));
    }
    Ok(())
}

#[test]
fn readers_refuse_mismatched_tokens_types_nonfinite_values_and_redundancy() -> Result<(), Error> {
    let good = roundtrip("long", "42")?;
    assert_eq!(NumberKind::Long.decode(&good)?, "42");
    for cell in [
        NumericCell {
            value: PhysicalNumber::Signed(42),
            token: Some("43".into()),
        },
        NumericCell {
            value: PhysicalNumber::Signed(42),
            token: Some("42".into()),
        },
        NumericCell {
            value: PhysicalNumber::Signed(42),
            token: Some("\"42\"".into()),
        },
        NumericCell {
            value: PhysicalNumber::UnsignedDecimal(42),
            token: None,
        },
    ] {
        assert!(NumberKind::Long.decode(&cell).is_err());
    }
    for cell in [
        NumericCell {
            value: PhysicalNumber::Approximate(Some(1.0)),
            token: None,
        },
        NumericCell {
            value: PhysicalNumber::Approximate(None),
            token: None,
        },
        NumericCell {
            value: PhysicalNumber::Approximate(Some(f64::INFINITY)),
            token: Some("1e400".into()),
        },
        NumericCell {
            value: PhysicalNumber::Approximate(Some(f64::NAN)),
            token: None,
        },
        NumericCell {
            value: PhysicalNumber::Approximate(Some(0.0)),
            token: Some("-0.0".into()),
        },
        NumericCell {
            value: PhysicalNumber::Approximate(None),
            token: Some("1".into()),
        },
    ] {
        assert!(NumberKind::Number.decode(&cell).is_err());
    }
    Ok(())
}

#[test]
fn codecs_reject_non_numeric_kinds_and_bound_retained_tokens() -> Result<(), Error> {
    // A numeric positive control keeps an unconditional refusal from passing.
    roundtrip("long", "1")?;
    for kind in ["keyword", "date", "json", "boolean", "unsigned", "unknown"] {
        assert!(NumberKind::from_native(kind).is_err());
    }
    let token = format!("0.{}", "0".repeat(1024 * 1024));
    let document = RawDocument::parse_with_limits(
        token.as_bytes(),
        Limits {
            max_bytes: token.len(),
            ..Limits::default()
        },
    )?;
    assert!(NumberKind::Number.encode(document.root()).is_err());
    assert!(
        NumberKind::Number
            .decode(&NumericCell {
                value: PhysicalNumber::Approximate(Some(0.0)),
                token: Some(token)
            })
            .is_err()
    );
    Ok(())
}
