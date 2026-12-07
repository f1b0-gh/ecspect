#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::SourceOwnedRecordPlan,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
fn fixture(s: &str) -> Result<Value, Error> {
    Ok(serde_json::from_str(s)?)
}
fn native() -> Result<ValidationPlan, Error> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/findings/finding".into(),
            activity: "open".into(),
            profiles: vec![
                "profiles/findings/event_aggregation".into(),
                "profiles/findings/original_size_primary".into(),
            ],
        },
    )
}
fn declarations() -> Result<(Value, Value), Error> {
    let mut reference = fixture(include_str!(
        "../../../fixtures/conversion/attack-export/source-reference.json"
    ))?;
    reference["dictionary"] = json!({"types":{"attributes":{"url_t":fixture(include_str!("../../../fixtures/conversion/attack-export/url-type.json"))?}}});
    let declaration = fixture(include_str!(
        "../../../fixtures/conversion/attack-export/declaration.json"
    ))?;
    Ok((
        reference,
        declaration["source_owned_groups"][0]["records"].clone(),
    ))
}
#[test]
fn array_owner_refusals_empty_input_and_exact_context_are_preserved() -> Result<(), Error> {
    let native = native()?;
    let (reference, mut spec) = declarations()?;
    spec["event_reference"] = json!("threat.indicator.ecspect.indicator.attack_refs");
    spec["event_binding"] = json!("indicator_attack_occurrences");
    let plan =
        SourceOwnedRecordPlan::compile_for_owner(&spec, &reference, &native, "threat.indicator")?;
    let text = include_str!("../../../fixtures/conversion/attack-owners/context.json");
    let context = RawDocument::parse(text.as_bytes())?;
    let one = RawDocument::parse(br#"[{"tactic":{"uid":"TA0002"}}]"#)?;
    let result = plan
        .project_for_owner(one.root(), &context, "/threat/indicator/1")
        .map_err(|e| Error::Invalid(format!("first pool: {e:?}")))?;
    let candidate = fixture(&result.candidate)?;
    assert_eq!(
        candidate["event"]["ecspect"]["attacks"],
        json!([{"tactic":{"id_ref":"/threat/tactic/id/0"}}])
    );
    assert_eq!(
        candidate["threat"]["indicator"][0],
        fixture(text)?["threat"]["indicator"][0]
    );
    assert_eq!(
        candidate["threat"]["indicator"][1]["ecspect"]["indicator"]["attack_refs"],
        json!(["/event/ecspect/attacks/0"])
    );
    assert!(
        result
            .fields
            .iter()
            .any(|p| p.source == "/0" && p.target == "/event/ecspect/attacks/0")
    );
    let empty = RawDocument::parse(b"[]")?;
    let result = plan
        .project_for_owner(empty.root(), &context, "/threat/indicator/1")
        .map_err(|e| Error::Invalid(format!("empty owner: {e:?}")))?;
    let value = fixture(&result.candidate)?;
    assert_eq!(value["event"]["ecspect"]["attacks"], json!([]));
    assert_eq!(
        value["threat"]["indicator"][1]["ecspect"]["indicator"]["attack_refs"],
        json!([])
    );
    assert!(result.fields.is_empty());
    let replay = RawDocument::parse(result.candidate.as_bytes())?;
    assert_eq!(
        plan.project_for_owner(empty.root(), &replay, "/threat/indicator/1")
            .map_err(|e| Error::Invalid(format!("empty replay: {e:?}")))?
            .candidate,
        result.candidate
    );
    for raw in [
        "null",
        "{}",
        "[null]",
        "[{}]",
        r#"[{"tactic":{"uid_numeric":1}}]"#,
        r#"[{"tactic":{"uid":"ok"}},{"extra":"x"}]"#,
    ] {
        let raw = RawDocument::parse(raw.as_bytes())?;
        assert!(
            plan.project_for_owner(raw.root(), &context, "/threat/indicator/1")
                .is_err(),
            "malformed source must refuse atomically"
        );
    }
    for bad_refs in [
        Value::Null,
        json!({}),
        json!("/event/ecspect/attacks/0"),
        json!(["/event/ecspect/attacks/99"]),
        json!(["/entity"]),
    ] {
        let mut wrong = candidate.clone();
        wrong["threat"]["indicator"][1]["ecspect"]["indicator"]["attack_refs"] = bad_refs;
        let encoded = serde_json::to_vec(&wrong)?;
        let document = RawDocument::parse(&encoded)?;
        assert!(
            plan.project_for_owner(one.root(), &document, "/threat/indicator/1")
                .is_err()
        );
    }
    let exact = text.replacen(
        "{",
        r#"{"extra_rows":[{"n":18446744073709551615},{"n":1.00000000000000000000000001}],"#,
        1,
    );
    let document = RawDocument::parse(exact.as_bytes())?;
    let result = plan
        .project_for_owner(one.root(), &document, "/threat/indicator/1")
        .map_err(|e| Error::Invalid(format!("exact projection: {e:?}")))?;
    let result = RawDocument::parse(result.candidate.as_bytes())?;
    let rows = result
        .root()
        .get("extra_rows")
        .ok_or_else(|| Error::Invalid("lost exact context".into()))?;
    assert_eq!(
        rows.at(0)
            .and_then(|x| x.get("n"))
            .and_then(|x| x.number_token()),
        Some("18446744073709551615")
    );
    assert_eq!(
        rows.at(1)
            .and_then(|x| x.get("n"))
            .and_then(|x| x.number_token()),
        Some("1.00000000000000000000000001")
    );
    Ok(())
}
