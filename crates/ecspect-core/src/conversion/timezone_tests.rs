#![forbid(unsafe_code)]

use super::{Error, offset_minutes};
use crate::raw_document::RawDocument;

#[test]
fn known_offsets_preserve_sign_minutes_and_extreme_allowed_offsets()
-> Result<(), Box<dyn std::error::Error>> {
    for (source, expected) in [
        ("-1080", "-18:00"),
        ("-720", "-12:00"),
        ("-300", "-05:00"),
        ("-60", "-01:00"),
        ("-59", "-00:59"),
        ("-1", "-00:01"),
        ("0", "+00:00"),
        ("1", "+00:01"),
        ("59", "+00:59"),
        ("60", "+01:00"),
        ("330", "+05:30"),
        ("345", "+05:45"),
        ("765", "+12:45"),
        ("1080", "+18:00"),
    ] {
        let document = RawDocument::parse(source.as_bytes())?;
        assert_eq!(
            offset_minutes(Some(document.root()))?,
            Some(expected.into())
        );
    }
    Ok(())
}

#[test]
fn absence_null_and_explicit_zero_are_different() -> Result<(), Box<dyn std::error::Error>> {
    for (source, expected) in [
        (r#"{}"#, Ok(None)),
        (r#"{"timezone_offset":null}"#, Err(Error::SourceType)),
        (r#"{"timezone_offset":0}"#, Ok(Some("+00:00".into()))),
    ] {
        let document = RawDocument::parse(source.as_bytes())?;
        assert_eq!(
            offset_minutes(document.root().get("timezone_offset")),
            expected
        );
        assert_eq!(document.write_compact()?, source);
    }
    Ok(())
}

#[test]
fn exact_integer_spellings_and_signed_zero_preserve_original_tokens()
-> Result<(), Box<dyn std::error::Error>> {
    for (source, expected) in [
        ("345.000", "+05:45"),
        ("345000e-3", "+05:45"),
        ("-3e2", "-05:00"),
        ("1080000e-3", "+18:00"),
        ("-1080.000000000000000000000", "-18:00"),
        ("-0", "+00:00"),
        ("-0.0", "+00:00"),
        ("0e999999999999999999999", "+00:00"),
    ] {
        let document = RawDocument::parse(source.as_bytes())?;
        assert_eq!(
            offset_minutes(Some(document.root()))?,
            Some(expected.into())
        );
        assert_eq!(document.root().number_token(), Some(source));
        assert_eq!(document.write_compact()?, source);
    }
    Ok(())
}

#[test]
fn wrong_types_and_exact_fractions_are_never_rounded() -> Result<(), Box<dyn std::error::Error>> {
    for source in [
        "null",
        "true",
        "false",
        "[]",
        "{}",
        "\"345\"",
        "\"+05:45\"",
        "\"-00:00\"",
        "\"Europe/Paris\"",
        "0.5",
        "-0.5",
        "345.000000000000000001",
        "1e-999999999999999999999",
    ] {
        let document = RawDocument::parse(source.as_bytes())?;
        assert_eq!(
            offset_minutes(Some(document.root())),
            Err(Error::SourceType),
            "{source}"
        );
    }
    Ok(())
}

#[test]
fn out_of_range_integers_refuse_without_wrapping_or_clamping()
-> Result<(), Box<dyn std::error::Error>> {
    for source in [
        "1081",
        "-1081",
        "1440",
        "-1440",
        "9223372036854775807",
        "-9223372036854775808",
        "9223372036854775808",
        "-9223372036854775809",
        "1e999999999999999999999",
        "-1e999999999999999999999",
    ] {
        let document = RawDocument::parse(source.as_bytes())?;
        assert_eq!(
            offset_minutes(Some(document.root())),
            Err(Error::Range),
            "{source}"
        );
    }
    Ok(())
}

#[test]
fn every_allowed_minute_is_read_back_by_the_independent_offset_parser()
-> Result<(), Box<dyn std::error::Error>> {
    for minutes in -1080_i32..=1080 {
        let source = minutes.to_string();
        let document = RawDocument::parse(source.as_bytes())?;
        let text = offset_minutes(Some(document.root()))?.ok_or("missing explicit offset")?;
        assert_eq!(text.len(), 6);
        assert_ne!(text, "-00:00");
        let parsed = text.parse::<chrono::FixedOffset>()?;
        assert_eq!(parsed.local_minus_utc(), minutes * 60);
    }
    Ok(())
}
