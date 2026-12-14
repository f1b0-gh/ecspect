//! Exact pinned root cardinalities and one atomic transaction over original ticket roots.
#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::SourceOwnedGroupPlan,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf};
fn compile<'a>(
    d: &Value,
    r: &Value,
    class: &str,
    c: &Catalogue,
    n: &'a ValidationPlan,
) -> Result<SourceOwnedGroupPlan<'a>, Error> {
    SourceOwnedGroupPlan::compile_with_catalogue(d, r, class, c, n)
}
#[test]
fn ticket_roots_convert_atomically_and_refuse_original_reference_aliases() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let native = ValidationPlan::compile(
        &catalogue,
        &Selection::Event {
            definition: "events/findings/finding".into(),
            activity: "open".into(),
            profiles: vec!["profiles/findings/original_size_primary".into()],
        },
    )?;
    let mut reference: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/tickets/classes-reference.json"
    ))?;
    reference["objects"] = json!({"ticket":serde_json::from_str::<Value>(include_str!("../../../fixtures/conversion/tickets/source-object.json"))?});
    reference["dictionary"] = json!({"types":{"attributes":{"url_t":serde_json::from_str::<Value>(include_str!("../../../fixtures/conversion/tickets/url-type.json"))?}}});
    let declaration: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/tickets/group.json"
    ))?;
    let plan = compile(
        &declaration,
        &reference,
        "detection_finding",
        &catalogue,
        &native,
    )?;
    let source = include_bytes!("../../../fixtures/conversion/tickets/source.json");
    let context = include_bytes!("../../../fixtures/conversion/tickets/context.json");
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/tickets/expected.json"
    ))?;
    let (candidate, report) = plan
        .project(source, context, &BTreeMap::new())
        .map_err(|e| Error::Invalid(format!("atomic roots: {e:?}")))?;
    assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
    let report = serde_json::to_value(report)?;
    assert_eq!(report["present"], true);
    assert_eq!(report["roots"][0]["source_field"], "ticket");
    assert_eq!(report["roots"][0]["records"], 1);
    assert_eq!(report["roots"][1]["records"], 2);
    assert!(
        report["fields"]
            .as_array()
            .ok_or_else(|| Error::Invalid("fields".into()))?
            .iter()
            .any(|p| p["source"] == "/tickets/1/status_id"
                && p["target"] == "/event/ecspect/ticket_observation/2/status")
    );
    let (replay, _) = plan
        .project(source, candidate.as_bytes(), &BTreeMap::new())
        .map_err(|e| Error::Invalid(format!("atomic replay: {e:?}")))?;
    assert_eq!(replay, candidate);
    let source_value: Value = serde_json::from_slice(source)?;
    let context_value: Value = serde_json::from_slice(context)?;
    let project = |s: &Value, c: &Value| -> Result<(Value, Value), Error> {
        let (v, r) = plan
            .project(
                &serde_json::to_vec(s)?,
                &serde_json::to_vec(c)?,
                &BTreeMap::new(),
            )
            .map_err(|e| Error::Invalid(format!("root case: {e:?}")))?;
        Ok((serde_json::from_str(&v)?, serde_json::to_value(r)?))
    };
    // Equal values do not authorize sharing a record across source occurrences.
    let mut alias = expected.clone();
    alias["event"]["ecspect"]["ticket_observation"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("pool".into()))?
        .pop();
    alias["event"]["ecspect"]["finding_context"]["ticket_refs"] = json!([
        "/event/ecspect/ticket_observation/0",
        "/event/ecspect/ticket_observation/1"
    ]);
    assert!(project(&source_value, &alias).is_err());
    // Canonical root replay follows append order, including equal-valued records.
    let mut reversed = expected.clone();
    reversed["event"]["ecspect"]["finding_context"]["ticket_refs"] = json!([
        "/event/ecspect/ticket_observation/2",
        "/event/ecspect/ticket_observation/1"
    ]);
    assert!(project(&source_value, &reversed).is_err());
    // A reference absent from the original pool cannot acquire authority from an earlier writer.
    let mut future = context_value.clone();
    future["event"]["ecspect"]["finding_context"]["ticket_refs"] = json!([
        "/event/ecspect/ticket_observation/0",
        "/event/ecspect/ticket_observation/1"
    ]);
    assert!(project(&source_value, &future).is_err());
    for (field, value) in [
        ("ticket_ref", json!(["/event/ecspect/ticket_observation/0"])),
        ("ticket_ref", json!("/event/ecspect/ticket_observation/00")),
        (
            "ticket_refs",
            json!([
                "/event/ecspect/ticket_observation/1",
                "/event/ecspect/ticket_observation/1"
            ]),
        ),
        (
            "ticket_refs",
            json!(["/url/0/original", "/event/ecspect/ticket_observation/2"]),
        ),
        ("ticket_refs", Value::Null),
    ] {
        let mut c = expected.clone();
        c["event"]["ecspect"]["finding_context"][field] = value;
        assert!(project(&source_value, &c).is_err());
    }
    for (field, value) in [
        ("ticket", Value::Null),
        ("ticket", json!([])),
        ("tickets", Value::Null),
        ("tickets", json!({})),
        ("class_uid", json!(2002)),
    ] {
        let mut s = source_value.clone();
        s[field] = value;
        assert!(project(&s, &context_value).is_err());
    }
    let mut late = source_value.clone();
    late["tickets"][1]["status_id"] = json!(99);
    late["tickets"][1]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("ticket".into()))?
        .remove("status");
    assert!(project(&late, &context_value).is_err());
    assert_eq!(serde_json::from_slice::<Value>(context)?, context_value);
    let mut only_array = source_value.clone();
    only_array
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("source".into()))?
        .remove("ticket");
    let (v, r) = project(&only_array, &context_value)?;
    assert_eq!(r["present"], true);
    assert_eq!(r["roots"][0]["present"], false);
    assert_eq!(r["roots"][1]["present"], true);
    assert_eq!(
        v["event"]["ecspect"]["ticket_observation"]
            .as_array()
            .map(Vec::len),
        Some(2)
    );
    assert!(
        v["event"]["ecspect"]["finding_context"]
            .get("ticket_ref")
            .is_none()
    );
    let empty = json!({"class_uid":2004,"tickets":[]});
    let (v, r) = project(&empty, &context_value)?;
    assert_eq!(v["event"]["ecspect"]["ticket_observation"], json!([]));
    assert_eq!(
        v["event"]["ecspect"]["finding_context"]["ticket_refs"],
        json!([])
    );
    assert_eq!(r["roots"][1]["present"], true);
    assert_eq!(r["roots"][1]["records"], 0);
    let (v, r) = project(&json!({"class_uid":2004}), &context_value)?;
    assert_eq!(v, context_value);
    assert_eq!(r["present"], false);
    assert_eq!(r["roots"][1]["present"], false);
    // Preserve an independently supplied array owner when only the scalar root is present.
    let mut unrelated = context_value.clone();
    unrelated["event"]["ecspect"]["ticket_observation"] =
        json!([{"binding":"foreign_record","record_uid":"unrelated"}]);
    unrelated["event"]["ecspect"]["finding_context"]["ticket_refs"] =
        json!(["/event/ecspect/ticket_observation/0"]);
    let one = json!({"class_uid":2004,"ticket":source_value["ticket"]});
    let (v, r) = project(&one, &unrelated)?;
    assert_eq!(
        v["event"]["ecspect"]["ticket_observation"][0],
        unrelated["event"]["ecspect"]["ticket_observation"][0]
    );
    assert_eq!(
        v["event"]["ecspect"]["finding_context"]["ticket_refs"],
        unrelated["event"]["ecspect"]["finding_context"]["ticket_refs"]
    );
    assert_eq!(
        v["event"]["ecspect"]["finding_context"]["ticket_ref"],
        "/event/ecspect/ticket_observation/1"
    );
    assert_eq!(r["roots"][1]["present"], false);
    let mut over = source_value.clone();
    over["tickets"] = Value::Array(vec![json!({"uid":"A"}); 4096]);
    assert!(project(&over, &context_value).is_err());
    // All seven pinned source class roots prepare; full activity route admission is separate.
    for class in reference["classes"]
        .as_object()
        .ok_or_else(|| Error::Invalid("classes".into()))?
        .keys()
    {
        compile(&declaration, &reference, class, &catalogue, &native)?;
    }
    for (pointer, value) in [
        ("/records/source_array", json!(true)),
        ("/roots/0/source_array", json!(false)),
        ("/roots/0/source_field", json!("ticket")),
        (
            "/roots/0/event_reference",
            json!("event.ecspect.finding_context.ticket_ref"),
        ),
        ("/roots/0/event_binding", json!("missing_binding")),
    ] {
        let mut d = declaration.clone();
        let (parent, key) = pointer
            .rsplit_once('/')
            .ok_or_else(|| Error::Invalid("pointer".into()))?;
        d.pointer_mut(parent)
            .ok_or_else(|| Error::Invalid("parent".into()))?[key] = value;
        assert!(compile(&d, &reference, "detection_finding", &catalogue, &native).is_err());
    }
    let mut too_many = declaration.clone();
    too_many["roots"] = Value::Array(vec![declaration["roots"][0].clone(); 17]);
    assert!(
        compile(
            &too_many,
            &reference,
            "detection_finding",
            &catalogue,
            &native
        )
        .is_err()
    );
    for field in ["ticket", "tickets"] {
        for value in [Value::Null, json!("false"), json!(field == "ticket")] {
            let mut r = reference.clone();
            r["classes"]["detection_finding"]["attributes"][field]["is_array"] = value;
            assert!(compile(&declaration, &r, "detection_finding", &catalogue, &native).is_err());
        }
    }
    let mut explicit = reference.clone();
    explicit["classes"]["detection_finding"]["attributes"]["ticket"]["is_array"] = json!(false);
    compile(
        &declaration,
        &explicit,
        "detection_finding",
        &catalogue,
        &native,
    )?;
    explicit["classes"]["detection_finding"]["attributes"]["tickets"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("attribute".into()))?
        .remove("is_array");
    assert!(
        compile(
            &declaration,
            &explicit,
            "detection_finding",
            &catalogue,
            &native
        )
        .is_err()
    );
    Ok(())
}
