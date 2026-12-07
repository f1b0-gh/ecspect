// Native query reference authority on the maintained catalogue; no conversion credit.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{NativeReferenceChain, NativeReferenceLink, Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::sync::OnceLock;
const ANCHOR: &str = "ecspect.target.query_info_observation";
const POINTER: &str = "/ecspect/target/query_info_observation";
fn plan() -> Result<&'static ValidationPlan, Error> {
    static PLAN: OnceLock<Result<ValidationPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let root = super::catalogue_root();
        ValidationPlan::compile(
            &Catalogue::load(&root)?,
            &Selection::State {
                definition: "states/live_evidence".into(),
            },
        )
    })
    .as_ref()
    .map_err(|e| Error::Invalid(e.to_string()))
}
fn declaration(kind: &str, identity: &str) -> NativeReferenceLink {
    let owner = match (kind, identity) {
        ("target_query", _) => "entity.target",
        ("generating_rule", _) => "rule",
        ("query_span", "uid") => "span",
        _ => "event",
    };
    let field = if identity == "uid" {
        "id"
    } else if owner == "event" {
        "action"
    } else {
        "name"
    };
    let suffix = if owner == "event" {
        "name".to_owned()
    } else {
        format!("{identity}_ref")
    };
    NativeReferenceLink {
        binding: format!("query_info_{kind}_{suffix}"),
        reference: format!("{identity}_ref"),
        owner: owner.into(),
        field: Some(field.into()),
        scope: None,
        select_alternative: false,
    }
}
fn document(kind: &str) -> Value {
    let (native, uid, name) = match kind {
        "target_query" => (
            "/entity/target/1",
            "/entity/target/1/id",
            "/entity/target/1/name",
        ),
        "generating_rule" => ("/rule/1", "/rule/1/id", "/rule/1/name"),
        "query_span" => ("/span", "/span/id", "/event/action"),
        _ => ("/event", "", "/event/action"),
    };
    let mut owner =
        json!({"binding":kind,"native_ref":native,"name_ref":name,"statement":"select 1"});
    if kind != "query_action" {
        owner["uid_ref"] = json!(uid);
    }
    json!({"ecspect":{"target":{"query_info_observation":owner}},
        "entity":{"target":[{"type":"query_info","id":"foreign","name":"foreign"},{"type":"query_info","id":"q1","name":"query"}]},
        "rule":[{"type":"generating_rule","id":"foreign","name":"foreign"},{"type":"generating_rule","id":"q1","name":"query"}],
        "span":{"id":"q1"},"event":{"action":"query"}})
}
#[test]
fn seven_named_native_identity_routes_compile_and_resolve() -> Result<(), Error> {
    for kind in [
        "target_query",
        "generating_rule",
        "query_span",
        "query_action",
    ] {
        for identity in ["name", "uid"] {
            if kind == "query_action" && identity == "uid" {
                continue;
            }
            let chain =
                NativeReferenceChain::compile(plan()?, ANCHOR, &[declaration(kind, identity)])?;
            let bytes = serde_json::to_vec(&document(kind))?;
            let doc = RawDocument::parse(&bytes)?;
            let resolved = chain.resolve(&doc, POINTER)?;
            println!("resolved {kind}/{identity}: {}", resolved.pointer);
            assert_eq!(
                resolved.value.and_then(|v| v.string()),
                Some(if identity == "uid" { "q1" } else { "query" }),
                "{kind}/{identity}"
            );
            assert_eq!(resolved.references, [format!("{POINTER}/{identity}_ref")]);
        }
    }
    Ok(())
}
#[test]
fn native_identity_refuses_inactive_binding_and_other_owner() -> Result<(), Error> {
    for kind in [
        "target_query",
        "generating_rule",
        "query_span",
        "query_action",
    ] {
        let chain = NativeReferenceChain::compile(plan()?, ANCHOR, &[declaration(kind, "name")])?;
        for mode in 0..3 {
            let mut ctx = document(kind);
            let owner = ctx
                .pointer_mut(POINTER)
                .ok_or_else(|| Error::Invalid("fixture owner absent".into()))?;
            match mode {
                0 => owner["binding"] = json!("unrelated"),
                1 => owner["name_ref"] = json!("/event/action/"),
                _ => {
                    owner["name_ref"] = json!(if kind == "target_query" {
                        "/entity/target/0/name"
                    } else if kind == "generating_rule" {
                        "/rule/0/name"
                    } else {
                        "/rule/1/name"
                    })
                }
            }
            let bytes = serde_json::to_vec(&ctx)?;
            assert!(
                chain
                    .resolve(&RawDocument::parse(&bytes)?, POINTER)
                    .is_err(),
                "{kind}/{mode}"
            );
        }
    }
    Ok(())
}

#[test]
fn explicit_event_owner_preserves_absence_and_refuses_arrays_and_null() -> Result<(), Error> {
    let selector = plan()?.object_selector("event")?;
    assert!(
        selector
            .select(&RawDocument::parse(br#"{}"#)?)?
            .occurrences
            .is_empty()
    );
    assert_eq!(
        selector
            .select(&RawDocument::parse(br#"{"event":{"action":"query"}}"#)?)?
            .occurrences
            .len(),
        1
    );
    for raw in [
        br#"{"event":[{"action":"query"}]}"#.as_slice(),
        br#"{"event":null}"#,
        br#"{"event":"query"}"#,
    ] {
        assert!(selector.select(&RawDocument::parse(raw)?).is_err());
    }
    Ok(())
}

fn numeric_link(kind: &str) -> NativeReferenceLink {
    NativeReferenceLink {
        binding: format!("query_info_{kind}_uid_numeric_ref"),
        reference: "uid_numeric_ref".into(),
        owner: match kind {
            "target_query" => "entity.target",
            "generating_rule" => "rule",
            _ => "span",
        }
        .into(),
        field: Some(
            if kind == "target_query" {
                "raw.uid_numeric"
            } else {
                "id"
            }
            .into(),
        ),
        scope: None,
        select_alternative: false,
    }
}

fn numeric_chain(
    plan: &ValidationPlan,
    link: NativeReferenceLink,
) -> Result<NativeReferenceChain, Error> {
    NativeReferenceChain::compile_number(plan, ANCHOR, &[link])
}

#[test]
fn native_numeric_reference_preserves_exact_original_number() -> Result<(), Error> {
    let chain = numeric_chain(plan()?, numeric_link("target_query"))?;
    let mut ctx = document("target_query");
    ctx["ecspect"]["target"]["query_info_observation"]["uid_numeric_ref"] =
        json!("/entity/target/1/raw/uid_numeric");
    ctx["entity"]["target"][1]["raw"] = json!({"uid_numeric":9007199254740993_u64});
    let bytes = serde_json::to_vec(&ctx)?;
    let doc = RawDocument::parse(&bytes)?;
    let found = chain.resolve(&doc, POINTER)?;
    assert_eq!(found.pointer, "/entity/target/1/raw/uid_numeric");
    assert_eq!(
        found.value.and_then(|v| v.number_token()),
        Some("9007199254740993")
    );
    assert_eq!(found.references, [format!("{POINTER}/uid_numeric_ref")]);
    Ok(())
}

#[test]
fn decimal_identity_references_retain_their_original_text() -> Result<(), Error> {
    for kind in ["generating_rule", "query_span"] {
        let chain = NativeReferenceChain::compile(plan()?, ANCHOR, &[numeric_link(kind)])?;
        let mut ctx = document(kind);
        let pointer = if kind == "generating_rule" {
            "/rule/1/id"
        } else {
            "/span/id"
        };
        let slot = ctx
            .pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid("fixture missing".into()))?;
        *slot = json!("9007199254740993");
        ctx["ecspect"]["target"]["query_info_observation"]["uid_numeric_ref"] = json!(pointer);
        let bytes = serde_json::to_vec(&ctx)?;
        let doc = RawDocument::parse(&bytes)?;
        assert_eq!(
            chain.resolve(&doc, POINTER)?.value.and_then(|v| v.string()),
            Some("9007199254740993")
        );
    }
    Ok(())
}

#[test]
fn numeric_authority_is_explicit_and_cannot_reuse_text_or_other_fields() -> Result<(), Error> {
    assert!(
        NativeReferenceChain::compile(plan()?, ANCHOR, &[numeric_link("target_query")]).is_err()
    );
    for kind in ["generating_rule", "query_span", "query_action"] {
        assert!(
            numeric_chain(plan()?, numeric_link(kind)).is_err(),
            "{kind}"
        );
    }
    for mode in 0..4 {
        let mut link = numeric_link("target_query");
        match mode {
            0 => link.binding = "query_info_target_query_uid_ref".into(),
            1 => link.reference = "uid_ref".into(),
            2 => link.owner = "rule".into(),
            _ => link.field = Some("other".into()),
        }
        assert!(numeric_chain(plan()?, link).is_err(), "{mode}");
    }
    Ok(())
}

#[test]
fn numeric_reference_refuses_foreign_owner_or_inactive_source_binding() -> Result<(), Error> {
    let chain = numeric_chain(plan()?, numeric_link("target_query"))?;
    let mut ctx = document("target_query");
    for index in [0, 1] {
        ctx["entity"]["target"][index]["raw"] = json!({"uid_numeric":9007199254740993_u64});
    }
    ctx["ecspect"]["target"]["query_info_observation"]["uid_numeric_ref"] =
        json!("/entity/target/1/raw/uid_numeric");
    for mode in 0..6 {
        let mut bad = ctx.clone();
        let owner = &mut bad["ecspect"]["target"]["query_info_observation"];
        match mode {
            0 => owner["uid_numeric_ref"] = json!("/entity/target/0/raw/uid_numeric"),
            1 => owner["binding"] = json!("query_action"),
            2 => owner["native_ref"] = json!("/entity/target/0"),
            3 => owner["uid_numeric_ref"] = json!(null),
            4 => owner["uid_numeric_ref"] = json!("/entity/target/1/raw/uid_numeric/"),
            _ => bad["entity"]["target"][1]["raw"] = json!([{"uid_numeric":9007199254740993_u64}]),
        }
        let bytes = serde_json::to_vec(&bad)?;
        let doc = RawDocument::parse(&bytes)?;
        assert!(chain.resolve(&doc, POINTER).is_err(), "{mode}");
    }
    Ok(())
}

#[test]
fn nested_numeric_shape_absence_and_original_tokens_are_preserved() -> Result<(), Error> {
    let chain = numeric_chain(plan()?, numeric_link("target_query"))?;
    let mut ctx = document("target_query");
    ctx["ecspect"]["target"]["query_info_observation"]["uid_numeric_ref"] =
        json!("/entity/target/1/raw/uid_numeric");
    ctx["entity"]["target"][1]["raw"] = json!({"uid_numeric":"TOKEN"});
    for token in [
        "-9223372036854775808",
        "9223372036854775807",
        "9007199254740993e0",
    ] {
        let bytes = serde_json::to_string(&ctx)?.replace("\"TOKEN\"", token);
        let doc = RawDocument::parse(bytes.as_bytes())?;
        assert_eq!(
            chain
                .resolve(&doc, POINTER)?
                .value
                .and_then(|v| v.number_token()),
            Some(token)
        );
    }
    ctx["entity"]["target"][1]["raw"] = json!({});
    let bytes = serde_json::to_vec(&ctx)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(chain.resolve(&doc, POINTER)?.value.is_none());
    for malformed in [
        json!(null),
        json!(7),
        json!("opaque"),
        json!([{"uid_numeric":1},{"uid_numeric":2}]),
    ] {
        ctx["entity"]["target"][1]["raw"] = malformed;
        let bytes = serde_json::to_vec(&ctx)?;
        let doc = RawDocument::parse(&bytes)?;
        assert!(chain.resolve(&doc, POINTER).is_err());
    }
    for field in [
        "raw..uid_numeric".to_owned(),
        "raw.uid_numeric.extra".to_owned(),
        "x.".repeat(600),
    ] {
        let mut link = numeric_link("target_query");
        link.field = Some(field);
        assert!(numeric_chain(plan()?, link).is_err());
    }
    Ok(())
}
