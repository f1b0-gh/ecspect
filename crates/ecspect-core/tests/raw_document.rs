use ecspect_core::{
    Error,
    raw_document::{Limits, RawDocument},
};

#[test]
fn raw_numbers_keep_tokens_and_exact_facts_through_writing() -> Result<(), Error> {
    let input = r#"{"a":[9007199254740993.1,1e-400,1e400,-0,18446744073709551615.0]}"#;
    let document = RawDocument::parse(input.as_bytes())?;
    assert_eq!(document.write_compact()?, input);
    let array = document
        .root()
        .get("a")
        .ok_or_else(|| Error::Invalid("missing array".into()))?;
    let last = array
        .at(4)
        .and_then(|n| n.number())
        .ok_or_else(|| Error::Invalid("missing number".into()))?;
    assert_eq!(last.as_u64(), Some(u64::MAX));
    assert!(
        !array
            .at(0)
            .and_then(|n| n.number())
            .is_some_and(|n| n.is_integer())
    );
    assert!(document.to_value_exact().is_err());
    let huge = format!("[1e{},1e-{}]", "9".repeat(256), "9".repeat(256));
    let document = RawDocument::parse(huge.as_bytes())?;
    assert_eq!(document.write_compact()?, huge);
    Ok(())
}

#[test]
fn duplicate_keys_and_private_looking_keys_have_unambiguous_meanings() -> Result<(), Error> {
    for input in [
        r#"{"a":1,"\u0061":2}"#,
        r#"[{"x":1,"x":2}]"#,
        "{} {}",
        "[01]",
        "[NaN]",
        "[1e]",
    ] {
        assert!(RawDocument::parse(input.as_bytes()).is_err(), "{input}");
    }
    let input = r#"{"$serde_json::private::Number":"1e400","$serde_json::private::RawValue":"null","x":[true,null,"λ",0.1]}"#;
    let document = RawDocument::parse(input.as_bytes())?;
    assert_eq!(
        document.to_value_exact()?,
        serde_json::from_str::<serde_json::Value>(input)?
    );
    assert_eq!(document.write_compact()?, input);
    Ok(())
}

#[test]
fn parsing_limits_apply_to_the_whole_tree() -> Result<(), Error> {
    let limits = Limits {
        max_bytes: 100,
        max_depth: 2,
        max_nodes: 4,
    };
    assert!(RawDocument::parse_with_limits(b"[[[0]]]", limits).is_err());
    assert!(RawDocument::parse_with_limits(b"[0,1,2,3]", limits).is_err());
    assert!(
        RawDocument::parse_with_limits(format!("\"{}\"", "a".repeat(99)).as_bytes(), limits)
            .is_err()
    );
    let document = RawDocument::parse_with_limits(b"[[0],1]", limits)?;
    assert_eq!(document.write_compact()?, "[[0],1]");
    Ok(())
}

#[test]
fn bounded_child_readers_preserve_exact_values_and_shared_node_budget() -> Result<(), Error> {
    let limits = Limits {
        max_bytes: 1024,
        max_depth: 8,
        max_nodes: 5,
    };
    let raw = br#"{"x":[[],{}],"y":1e400}"#;
    let doc = RawDocument::parse_with_limits(raw, limits)?;
    assert_eq!(doc.write_compact()?.as_bytes(), raw);
    let tight = Limits {
        max_nodes: 4,
        ..limits
    };
    assert!(
        matches!(RawDocument::parse_with_limits(raw,tight),Err(Error::Invalid(ref message)) if message.contains("node limit"))
    );
    for empty in [b"{}".as_slice(), b"[]"] {
        assert!(
            RawDocument::parse_with_limits(
                empty,
                Limits {
                    max_nodes: 1,
                    ..limits
                }
            )
            .is_ok()
        );
    }
    let duplicate = RawDocument::parse_with_limits(
        br#"{"a":1,"\u0061":2}"#,
        Limits {
            max_nodes: 2,
            ..limits
        },
    );
    assert!(
        matches!(duplicate,Err(Error::Invalid(ref message)) if message=="duplicate JSON key: a")
    );
    Ok(())
}
