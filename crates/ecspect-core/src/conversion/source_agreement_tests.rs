use super::*;
use crate::raw_document::RawDocument;
use serde_json::json;

fn reference() -> Value {
    json!({"objects":{
        "owner":{"attributes":{
            "legacy":{"type":"string_t","requirement":"optional"},
            "application":{"type":"object_t","object_type":"application","requirement":"optional"}}},
        "application":{"attributes":{"name":{"type":"string_t","requirement":"optional"}}}
    }})
}
fn pair() -> SourceTextAgreement {
    SourceTextAgreement {
        left: vec!["legacy".into()],
        right: vec!["application".into(), "name".into()],
    }
}

#[test]
fn missing_and_equal_decoded_text_are_preserved_without_coercion() -> Result<(), Error> {
    let plan = Plan::compile(&reference(), "owner", &[pair()])?;
    for raw in [
        r#"{}"#,
        r#"{"legacy":"x"}"#,
        r#"{"application":{"name":"x"}}"#,
        r#"{"legacy":"","application":{"name":""}}"#,
        r#"{"legacy":"\u0041","application":{"name":"A","unrelated":42}}"#,
    ] {
        assert!(
            plan.validate(RawDocument::parse(raw.as_bytes())?.root())
                .is_ok(),
            "{raw}"
        );
    }
    for raw in [
        r#"{"legacy":"x","application":{"name":"X"}}"#,
        r#"{"legacy":"x","application":{"name":"x "}}"#,
        r#"{"legacy":"é","application":{"name":"e\u0301"}}"#,
    ] {
        assert!(
            plan.validate(RawDocument::parse(raw.as_bytes())?.root())
                .is_err(),
            "{raw}"
        );
    }
    Ok(())
}

#[test]
fn absent_peer_does_not_hide_present_null_arrays_or_wrong_types() -> Result<(), Error> {
    let plan = Plan::compile(&reference(), "owner", &[pair()])?;
    for raw in [
        r#"{"legacy":null}"#,
        r#"{"legacy":18446744073709551615}"#,
        r#"{"legacy":false}"#,
        r#"{"application":null}"#,
        r#"{"application":"x"}"#,
        r#"{"application":[]}"#,
        r#"{"application":[{"name":"x"}]}"#,
        r#"{"application":{"name":null}}"#,
        r#"{"application":{"name":{}}}"#,
        r#"{"application":{"name":["x"]}}"#,
    ] {
        assert!(
            plan.validate(RawDocument::parse(raw.as_bytes())?.root())
                .is_err(),
            "{raw}"
        );
    }
    Ok(())
}

#[test]
fn compiler_uses_pinned_text_aliases_and_refuses_unsupported_shapes() -> Result<(), Error> {
    let mut source = reference();
    source["objects"]["application"]["attributes"]["name"]["type"] = json!("name_t");
    source["dictionary"] = json!({"types":{"attributes":{"name_t":{"type":"string_t"}}}});
    Plan::compile(&source, "owner", &[pair()])?;
    for mutation in 0..7 {
        let mut invalid = source.clone();
        match mutation {
            0 => invalid["objects"]["application"]["attributes"]["name"]["is_array"] = json!(true),
            1 => invalid["objects"]["owner"]["attributes"]["application"]["is_array"] = json!(true),
            2 => invalid["objects"]["application"]["attributes"]["name"]["enum"] = json!({}),
            3 => invalid["objects"]["application"]["attributes"]["name"]["type"] = json!("long_t"),
            4 => {
                invalid["objects"]["owner"]["attributes"]["application"]["object_type"] =
                    json!("absent")
            }
            5 => invalid["dictionary"]["types"]["attributes"]["name_t"]["type"] = json!("name_t"),
            _ => {
                invalid["objects"]["application"]["attributes"]["name"]["requirement"] = Value::Null
            }
        }
        assert!(
            Plan::compile(&invalid, "owner", &[pair()]).is_err(),
            "mutation {mutation}"
        );
    }
    Ok(())
}

#[test]
fn count_depth_name_and_duplicate_limits_are_explicit_and_inclusive() -> Result<(), Error> {
    let mut source = reference();
    for i in 0..18 {
        source["objects"]["owner"]["attributes"][format!("f{i}")] =
            json!({"type":"string_t","requirement":"optional"});
    }
    let pairs: Vec<_> = (0..9)
        .map(|i| SourceTextAgreement {
            left: vec![format!("f{}", i * 2)],
            right: vec![format!("f{}", i * 2 + 1)],
        })
        .collect();
    Plan::compile(&source, "owner", &pairs[..8])?;
    assert!(Plan::compile(&source, "owner", &pairs).is_err());
    assert!(Plan::compile(&source, "owner", &[pair(), pair()]).is_err());
    let reversed = SourceTextAgreement {
        left: pair().right,
        right: pair().left,
    };
    assert!(Plan::compile(&source, "owner", &[pair(), reversed]).is_err());
    let identical = SourceTextAgreement {
        left: vec!["legacy".into()],
        right: vec!["legacy".into()],
    };
    assert!(Plan::compile(&source, "owner", &[identical]).is_err());
    for length in [128, 129] {
        let name = "n".repeat(length);
        source["objects"]["owner"]["attributes"][&name] =
            json!({"type":"string_t","requirement":"optional"});
        let comparison = SourceTextAgreement {
            left: vec![name],
            right: vec!["legacy".into()],
        };
        assert_eq!(
            Plan::compile(&source, "owner", &[comparison]).is_ok(),
            length == 128
        );
    }
    // A finite literal path may revisit a declared type; its expansion is still bounded.
    source["objects"]["owner"]["attributes"]["next"] =
        json!({"type":"object_t","object_type":"owner","requirement":"optional"});
    for length in [8, 9] {
        let mut right = vec!["next".into(); length - 1];
        right.push("legacy".into());
        let comparison = SourceTextAgreement {
            left: vec!["legacy".into()],
            right,
        };
        assert_eq!(
            Plan::compile(&source, "owner", &[comparison]).is_ok(),
            length == 8
        );
    }
    Ok(())
}
