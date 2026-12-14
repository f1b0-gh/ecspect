use ecspect_core::{
    analytics::observations::values::ValuePlan, observables::extract::ExtractedAtom,
    raw_document::RawDocument,
};
use std::cmp::Ordering;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn decimal_key(text: &str, limit: usize) -> Result<Option<String>> {
    let document = RawDocument::parse(text.as_bytes())?;
    Ok(document
        .root()
        .number()
        .ok_or("not a number")?
        .order_key(limit))
}

#[test]
fn decimal_key_order_matches_an_independent_bounded_rational_oracle() -> Result {
    let mut cases = Vec::new();
    for coefficient in [-1001_i128, -11, -10, -1, 0, 1, 9, 10, 11, 999] {
        for exponent in -8_i32..=8 {
            let scale = 10_i128.pow(exponent.unsigned_abs());
            let (numerator, denominator) = if exponent >= 0 {
                (coefficient * scale, 1)
            } else {
                (coefficient, scale)
            };
            for token in [
                format!("{coefficient}e{exponent}"),
                format!("{coefficient}.00e{exponent}"),
            ] {
                let key = decimal_key(&token, 4096)?.ok_or("key refused")?;
                cases.push((token, key, numerator, denominator));
            }
        }
    }
    assert_eq!(cases.len(), 340);
    for (a, ka, na, da) in &cases {
        for (b, kb, nb, db) in &cases {
            let oracle = (na * db).cmp(&(nb * da));
            assert_eq!(ka.as_bytes().cmp(kb.as_bytes()), oracle, "{a} vs {b}");
        }
    }
    Ok(())
}

#[test]
fn sign_zero_coefficient_prefixes_and_unsigned_limits_have_explicit_order() -> Result {
    let ascending = [
        "-1e400",
        "-18446744073709551616",
        "-9223372036854775808",
        "-10",
        "-1.201",
        "-1.2",
        "-1",
        "-0.10000000000000000001",
        "-0.1",
        "-1e-400",
        "0",
        "1e-400",
        "0.1",
        "0.10000000000000000001",
        "1",
        "1.2",
        "1.201",
        "9.9",
        "10",
        "9007199254740992",
        "9007199254740993",
        "18446744073709551615",
        "18446744073709551616",
        "1e400",
    ];
    let keys = ascending
        .iter()
        .map(|t| decimal_key(t, 4096)?.ok_or_else(|| "key refused".into()))
        .collect::<Result<Vec<String>>>()?;
    assert!(keys.windows(2).all(|p| p[0].as_bytes() < p[1].as_bytes()));
    for (a, b) in [
        ("-0e9999", "0"),
        ("1.2000", "120e-2"),
        ("10.0", "1e1"),
        ("-9007199254740993", "-90071992547409930e-1"),
    ] {
        assert_eq!(decimal_key(a, 4096)?, decimal_key(b, 4096)?);
    }
    Ok(())
}

#[test]
fn arbitrary_exponents_remain_compact_and_ordered_across_carry() -> Result {
    let huge = "9".repeat(512);
    let bigger = format!("1{}", "0".repeat(512));
    let ascending = [
        format!("-1e{bigger}"),
        format!("-1e{huge}"),
        "-1e400".into(),
        "-1e-400".into(),
        format!("-1e-{huge}"),
        format!("-1e-{bigger}"),
        "0".into(),
        format!("1e-{bigger}"),
        format!("1e-{huge}"),
        "1e-400".into(),
        "1e400".into(),
        format!("1e{huge}"),
        format!("1e{bigger}"),
    ];
    let mut previous: Option<String> = None;
    for token in ascending {
        let key = decimal_key(&token, 1024)?.ok_or("huge exponent expanded or refused")?;
        assert!(key.len() <= token.len() + 24);
        assert!(key.is_ascii());
        if let Some(old) = previous {
            assert!(old.as_bytes() < key.as_bytes(), "{token}");
        }
        previous = Some(key);
    }
    Ok(())
}

#[test]
fn caller_bounds_are_exact_and_do_not_change_original_tokens() -> Result {
    for token in ["0", "-0.000", "1.2010", "-1.2010", "1e-400", "-1e400"] {
        let key = decimal_key(token, 4096)?.ok_or("key refused")?;
        assert_eq!(decimal_key(token, key.len())?, Some(key.clone()));
        assert!(decimal_key(token, key.len() - 1)?.is_none());
        let doc = RawDocument::parse(token.as_bytes())?;
        let atom = ExtractedAtom::Original(doc.root());
        let value = ValuePlan::new("double")?.check(&atom)?;
        assert_eq!(value.order_key()?, Some(key));
        assert_eq!(serde_json::to_string(value.original())?, token);
    }
    Ok(())
}

#[test]
fn address_and_millisecond_keys_follow_their_native_orders() -> Result {
    for (kind, tokens) in [
        (
            "ip",
            vec![
                r#""::""#,
                r#""::1""#,
                r#""192.0.2.2""#,
                r#""192.0.2.10""#,
                r#""2001:db8::1""#,
                r#""ffff::""#,
            ],
        ),
        (
            "date",
            vec![
                "-9223372036854775808",
                "-1",
                "0",
                "1",
                "9223372036854775807",
            ],
        ),
    ] {
        let plan = ValuePlan::new(kind)?;
        let docs = tokens
            .iter()
            .map(|v| RawDocument::parse(v.as_bytes()))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let atoms = docs
            .iter()
            .map(|d| ExtractedAtom::Original(d.root()))
            .collect::<Vec<_>>();
        let checked = atoms
            .iter()
            .map(|a| plan.check(a))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for pair in checked.windows(2) {
            assert_eq!(pair[0].compare(&pair[1])?, Ordering::Less);
            assert!(
                pair[0].order_key()?.ok_or("missing key")?
                    < pair[1].order_key()?.ok_or("missing key")?
            );
        }
    }
    for (kind, a, b) in [
        ("ip", r#""192.0.2.1""#, r#""::ffff:c000:201""#),
        ("date", "1", r#""1970-01-01T01:00:00.001+01:00""#),
    ] {
        let plan = ValuePlan::new(kind)?;
        let a = RawDocument::parse(a.as_bytes())?;
        let b = RawDocument::parse(b.as_bytes())?;
        let a = ExtractedAtom::Original(a.root());
        let b = ExtractedAtom::Original(b.root());
        assert_eq!(plan.check(&a)?.order_key()?, plan.check(&b)?.order_key()?);
    }
    Ok(())
}

#[test]
fn equality_only_types_do_not_acquire_an_artificial_order() -> Result {
    for (kind, token) in [
        ("keyword", r#""text""#),
        ("wildcard", r#""*""#),
        ("boolean", "true"),
        ("geo_point", "[2,48]"),
    ] {
        let doc = RawDocument::parse(token.as_bytes())?;
        let atom = ExtractedAtom::Original(doc.root());
        assert!(ValuePlan::new(kind)?.check(&atom)?.order_key()?.is_none());
    }
    Ok(())
}
