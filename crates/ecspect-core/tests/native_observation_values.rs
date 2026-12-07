use ecspect_core::{
    analytics::observations::values::{ValueError, ValuePlan},
    observables::extract::ExtractedAtom,
    raw_document::RawDocument,
};
use std::{cmp::Ordering, error::Error};
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

fn compare(kind: &str, left: &[u8], right: &[u8], equal: bool, order: Option<Ordering>) -> Result {
    let plan = ValuePlan::new(kind)?;
    let left = RawDocument::parse(left)?;
    let right = RawDocument::parse(right)?;
    let a = ExtractedAtom::Original(left.root());
    let b = ExtractedAtom::Original(right.root());
    let a = plan.check(&a)?;
    let b = plan.check(&b)?;
    assert_eq!(a.equals(&b), equal);
    assert_eq!(a.comparison_key()? == b.comparison_key()?, equal);
    match order {
        Some(wanted) => assert_eq!(a.compare(&b)?, wanted),
        None => assert!(matches!(a.compare(&b), Err(ValueError::UnsupportedOrder))),
    }
    Ok(())
}

#[test]
fn integer_comparisons_do_not_round_above_two_to_the_53() -> Result {
    compare(
        "long",
        b"9007199254740993",
        b"9007199254740993.0",
        true,
        Some(Ordering::Equal),
    )?;
    compare(
        "long",
        b"9007199254740993",
        b"9007199254740992",
        false,
        Some(Ordering::Greater),
    )?;
    compare(
        "unsigned_long",
        b"18446744073709551615",
        b"18446744073709551614",
        false,
        Some(Ordering::Greater),
    )?;
    compare(
        "long",
        b"-9223372036854775808",
        b"-9223372036854775807",
        false,
        Some(Ordering::Less),
    )?;
    Ok(())
}

#[test]
fn decimal_comparison_preserves_native_precision_without_binary_quantization() -> Result {
    compare(
        "double",
        b"0.1",
        b"0.10000000000000000001",
        false,
        Some(Ordering::Less),
    )?;
    compare(
        "float",
        b"0.1",
        b"0.10000000000000000001",
        false,
        Some(Ordering::Less),
    )?;
    compare("double", b"1e400", b"10e399", true, Some(Ordering::Equal))?;
    compare(
        "double",
        b"-0.000",
        b"0e999999",
        true,
        Some(Ordering::Equal),
    )?;
    compare(
        "double",
        b"1e999999999999999999999999",
        b"1e999999999999999999999998",
        false,
        Some(Ordering::Greater),
    )?;
    let doc = RawDocument::parse(b"9007199254740993.000")?;
    let atom = ExtractedAtom::Original(doc.root());
    let checked = ValuePlan::new("double")?.check(&atom)?;
    assert_eq!(
        serde_json::to_string(checked.original())?,
        "9007199254740993.000"
    );
    Ok(())
}

#[test]
fn canonical_decimal_keys_are_stable_without_expanding_exponents() -> Result {
    for (raw, expected) in [
        ("100.00", "1e2"),
        ("-0e99999", "0"),
        ("-0.01200", "-12e-3"),
        ("1e999999999999999999999", "1e999999999999999999999"),
    ] {
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert_eq!(
            doc.root()
                .number()
                .ok_or("number absent")?
                .canonical_token(),
            expected
        );
    }
    Ok(())
}

#[test]
fn integer_domains_refuse_overflow_fractions_null_and_string_coercion() -> Result {
    for (kind, raw) in [
        ("byte", "128"),
        ("short", "32768"),
        ("integer", "2147483648"),
        ("long", "9223372036854775808"),
        ("unsigned_long", "18446744073709551616"),
        ("unsigned_long", "-1"),
        ("long", "1.00000000000000000001"),
        ("long", "null"),
        ("long", "\"42\""),
    ] {
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert!(
            ValuePlan::new(kind)?
                .check(&ExtractedAtom::Original(doc.root()))
                .is_err()
        );
    }
    for (kind, raw) in [
        ("byte", "127"),
        ("short", "-32768"),
        ("integer", "2147483647"),
        ("unsigned_long", "0"),
    ] {
        let doc = RawDocument::parse(raw.as_bytes())?;
        ValuePlan::new(kind)?.check(&ExtractedAtom::Original(doc.root()))?;
    }
    Ok(())
}

#[test]
fn ipv4_and_mapped_ipv6_compare_in_the_same_address_space() -> Result {
    compare(
        "ip",
        br#""192.0.2.1""#,
        br#""::ffff:c000:201""#,
        true,
        Some(Ordering::Equal),
    )?;
    compare(
        "ip",
        br#""2001:db8::1""#,
        br#""2001:0db8:0:0:0:0:0:1""#,
        true,
        Some(Ordering::Equal),
    )?;
    compare(
        "ip",
        br#""192.0.2.2""#,
        br#""192.0.2.10""#,
        false,
        Some(Ordering::Less),
    )?;
    for raw in [br#""192.0.2.1/24""#.as_slice(), br#""not-an-ip""#, br#"42"#] {
        let doc = RawDocument::parse(raw)?;
        assert!(
            ValuePlan::new("ip")?
                .check(&ExtractedAtom::Original(doc.root()))
                .is_err()
        );
    }
    let atom = ExtractedAtom::Text("2001:db8::1".into());
    ValuePlan::new("ip")?.check(&atom)?;
    Ok(())
}

#[test]
fn literal_strings_are_case_sensitive_and_have_no_wildcard_semantics() -> Result {
    compare(
        "keyword",
        br#""*.example.org""#,
        br#""a.example.org""#,
        false,
        None,
    )?;
    compare("wildcard", br#""UPPER""#, br#""upper""#, false, None)?;
    compare("wildcard", br#""a*b""#, br#""a*b""#, true, None)?;
    let text = ExtractedAtom::Text("literal".into());
    let keyword = ValuePlan::new("keyword")?;
    let wildcard = ValuePlan::new("wildcard")?;
    let a = keyword.check(&text)?;
    let b = wildcard.check(&text)?;
    assert!(!a.equals(&b));
    assert_ne!(a.comparison_key()?, b.comparison_key()?);
    assert!(matches!(a.compare(&b), Err(ValueError::TypeMismatch)));
    Ok(())
}

#[test]
fn dates_compare_exact_milliseconds_and_refuse_uncertain_or_lossy_instants() -> Result {
    compare(
        "date",
        br#""1970-01-01T01:00:00.001+01:00""#,
        b"1",
        true,
        Some(Ordering::Equal),
    )?;
    compare(
        "date",
        br#""1970-01-01T00:00:00.001000000000Z""#,
        b"1.0",
        true,
        Some(Ordering::Equal),
    )?;
    compare(
        "date",
        b"-1",
        br#""1970-01-01T00:00:00Z""#,
        false,
        Some(Ordering::Less),
    )?;
    for raw in [
        br#""1970-01-01T00:00:00.0000000001Z""#.as_slice(),
        br#""1970-01-01T00:00:00-00:00""#,
        br#""2016-12-31T23:59:60Z""#,
        br#""1970-01-01T00:00:00""#,
        br#""2024-02-30T00:00:00Z""#,
    ] {
        let doc = RawDocument::parse(raw)?;
        let error = ValuePlan::new("date")?
            .check(&ExtractedAtom::Original(doc.root()))
            .err()
            .ok_or("invalid instant accepted")?;
        assert!(matches!(error, ValueError::Temporal(_)));
        assert!(error.source().is_some());
    }
    Ok(())
}

#[test]
fn geo_equality_keeps_the_reported_representation_and_exact_numeric_spelling() -> Result {
    compare(
        "geo_point",
        br#"{"lon":2,"lat":48}"#,
        br#"{"lat":48,"lon":2}"#,
        true,
        None,
    )?;
    compare(
        "geo_point",
        br#"{"lon":2,"lat":48}"#,
        br#"{"lat":48.0,"lon":2.0}"#,
        false,
        None,
    )?;
    compare(
        "geo_point",
        br#"{"lon":2,"lat":48}"#,
        br#"[2,48]"#,
        false,
        None,
    )?;
    for raw in [
        br#"[181,48]"#.as_slice(),
        br#"[2,90.000000000000000001]"#,
        br#"{"lat":"48","lon":2}"#,
        br#"[2]"#,
        br#"null"#,
    ] {
        let doc = RawDocument::parse(raw)?;
        assert!(
            ValuePlan::new("geo_point")?
                .check(&ExtractedAtom::Original(doc.root()))
                .is_err()
        );
    }
    compare("geo_point", br#""u09tvw0f""#, br#""u09tvw0f""#, true, None)?;
    Ok(())
}

#[test]
fn booleans_and_resource_bounds_are_explicit() -> Result {
    compare("boolean", b"true", b"false", false, None)?;
    for kind in ["unknown", "object", "scaled_float"] {
        assert!(ValuePlan::new(kind).is_err());
    }
    for kind in ["keyword", "wildcard"] {
        ValuePlan::new(kind)?.check(&ExtractedAtom::Text("a".repeat(32_000)))?;
        assert!(
            ValuePlan::new(kind)?
                .check(&ExtractedAtom::Text("a".repeat(32_001)))
                .is_err()
        );
    }
    let doc = RawDocument::parse(br#""true""#)?;
    assert!(
        ValuePlan::new("boolean")?
            .check(&ExtractedAtom::Original(doc.root()))
            .is_err()
    );
    Ok(())
}
