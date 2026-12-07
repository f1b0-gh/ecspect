//! The complete pinned ticket object and independent native expected fixture.
#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::SourceOwnedRecordPlan,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::path::PathBuf;
fn compile<'a>(
    d: &Value,
    r: &Value,
    c: &Catalogue,
    n: &'a ValidationPlan,
) -> Result<SourceOwnedRecordPlan<'a>, Error> {
    SourceOwnedRecordPlan::compile_with_catalogue(d, r, c, n)
}
#[test]
fn complete_tickets_preserve_all_fields_and_validate_pinned_code_label_pairs() -> Result<(), Error>
{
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
    let reference = json!({"objects":{"ticket":serde_json::from_str::<Value>(include_str!("../../../fixtures/conversion/tickets/source-object.json"))?},"dictionary":{"types":{"attributes":{"url_t":serde_json::from_str::<Value>(include_str!("../../../fixtures/conversion/tickets/url-type.json"))?}}}});
    let declaration: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/tickets/records.json"
    ))?;
    let scalar = compile(&declaration, &reference, &catalogue, &native)?;
    // Complete enum bodies must not silently use the metadata-free entry point.
    assert!(SourceOwnedRecordPlan::compile(&declaration, &reference, &native).is_err());
    let mut array = declaration.clone();
    array["source_array"] = json!(true);
    array["event_reference"] = json!("event.ecspect.finding_context.ticket_refs");
    array["event_binding"] = json!("finding_ticket_refs");
    let array = compile(&array, &reference, &catalogue, &native)?;
    let source = RawDocument::parse(include_bytes!(
        "../../../fixtures/conversion/tickets/source.json"
    ))?;
    let context = RawDocument::parse(include_bytes!(
        "../../../fixtures/conversion/tickets/context.json"
    ))?;
    let ticket = source
        .root()
        .get("ticket")
        .ok_or_else(|| Error::Invalid("fixture ticket".into()))?;
    let tickets = source
        .root()
        .get("tickets")
        .ok_or_else(|| Error::Invalid("fixture tickets".into()))?;
    let first = scalar
        .project(ticket, &context)
        .map_err(|e| Error::Invalid(format!("full scalar ticket: {e:?}")))?;
    let second = array
        .project(tickets, &RawDocument::parse(first.candidate.as_bytes())?)
        .map_err(|e| Error::Invalid(format!("full ticket array: {e:?}")))?;
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/tickets/expected.json"
    ))?;
    assert_eq!(serde_json::from_str::<Value>(&second.candidate)?, expected);
    let repeated = scalar
        .project(ticket, &RawDocument::parse(second.candidate.as_bytes())?)
        .map_err(|e| Error::Invalid(format!("scalar replay: {e:?}")))?;
    let repeated = array
        .project(tickets, &RawDocument::parse(repeated.candidate.as_bytes())?)
        .map_err(|e| Error::Invalid(format!("array replay: {e:?}")))?;
    assert_eq!(repeated.candidate, second.candidate);
    assert!(
        first.fields.iter().any(|p| p.source == "/status_id"
            && p.target == "/event/ecspect/ticket_observation/0/status")
    );
    assert!(
        first.fields.iter().any(|p| p.source == "/status"
            && p.target == "/event/ecspect/ticket_observation/0/status_label")
    );
    let project = |v: &Value| -> Result<Value, Error> {
        let bytes = serde_json::to_vec(v)?;
        let r = scalar
            .project(RawDocument::parse(&bytes)?.root(), &context)
            .map_err(|e| Error::Invalid(format!("ticket pair: {e:?}")))?;
        let v: Value = serde_json::from_str(&r.candidate)?;
        Ok(v["event"]["ecspect"]["ticket_observation"][0].clone())
    };
    for (source_id, label, target_id, target_label, unmapped) in [
        (
            "status_id",
            "status",
            "status",
            "status_label",
            "unmapped_status_code",
        ),
        (
            "type_id",
            "type",
            "ticket_type",
            "type_label",
            "unmapped_type_code",
        ),
    ] {
        let attrs = &reference["objects"]["ticket"]["attributes"];
        let table = attrs[source_id]["enum"]
            .as_object()
            .ok_or_else(|| Error::Invalid("enum fixture".into()))?;
        for (key, def) in table {
            let id = key
                .parse::<u64>()
                .map_err(|_| Error::Invalid("code".into()))?;
            let caption = if id == 99 {
                "Vendor-specific"
            } else {
                def["caption"]
                    .as_str()
                    .ok_or_else(|| Error::Invalid("caption".into()))?
            };
            let mut input = json!({"uid":"A"});
            input[source_id] = json!(id);
            input[label] = json!(caption);
            let got = project(&input)?;
            assert_eq!(got[target_label], caption);
            if [0, 99].contains(&id) {
                assert_eq!(got[unmapped], id);
                assert!(got.get(target_id).is_none());
            } else {
                let values = if source_id == "status_id" {
                    vec![
                        "new",
                        "in_progress",
                        "notified",
                        "on_hold",
                        "resolved",
                        "closed",
                        "canceled",
                        "reopened",
                    ]
                } else {
                    vec!["internal", "external"]
                };
                assert_eq!(got[target_id], values[(id - 1) as usize]);
                assert!(got.get(unmapped).is_none());
            }
        }
        for text in ["", "Independent caption"] {
            let mut v = json!({"uid":"A"});
            v[label] = json!(text);
            let got = project(&v)?;
            assert_eq!(got[target_label], text);
            assert!(got.get(target_id).is_none());
            assert!(got.get(unmapped).is_none());
        }
        for (id, caption) in [
            (json!(1), json!("Wrong")),
            (json!(0), json!("New")),
            (json!(99), json!("")),
            (json!(99), json!(" \t")),
            (json!(99), Value::Null),
            (json!(-1), json!("X")),
            (json!(1.1), json!("X")),
            (json!(100), json!("X")),
            (json!("1"), json!("X")),
            (json!(true), json!("X")),
            (Value::Null, json!("X")),
            (json!([]), json!("X")),
        ] {
            let mut v = json!({"uid":"A"});
            v[source_id] = id;
            v[label] = caption;
            assert!(project(&v).is_err(), "{v}");
        }
        let mut no_label = json!({"uid":"A"});
        no_label[source_id] = json!(99);
        assert!(project(&no_label).is_err());
    }
    for v in [
        json!({"uid":""}),
        json!({"src_url":"https://support.example/only-url"}),
    ] {
        project(&v)?;
    }
    assert!(project(&json!({"title":"no identifier or URL"})).is_err());
    for token in [
        "1.00000000000000000001",
        "1e9999999999999999999999999999",
        "-1",
    ] {
        let bytes = format!("{{\"uid\":\"A\",\"status_id\":{token}}}");
        assert!(
            scalar
                .project(RawDocument::parse(bytes.as_bytes())?.root(), &context)
                .is_err()
        );
    }
    for token in ["1.0", "1e0"] {
        let bytes = format!("{{\"uid\":\"A\",\"status_id\":{token}}}");
        let r = scalar
            .project(RawDocument::parse(bytes.as_bytes())?.root(), &context)
            .map_err(|e| Error::Invalid(format!("exact integral spelling: {e:?}")))?;
        let v: Value = serde_json::from_str(&r.candidate)?;
        assert_eq!(
            v["event"]["ecspect"]["ticket_observation"][0]["status"],
            "new"
        );
    }
    // An error in a late record yields no partially converted candidate.
    let invalid = RawDocument::parse(br#"[{"uid":"A","status_id":1},{"uid":"B","status_id":99}]"#)?;
    assert!(array.project(invalid.root(), &context).is_err());
    for (pointer, value) in [
        (
            "/enumerations/0/target_object",
            json!("objects/extensions/ticket_source_url"),
        ),
        (
            "/enumerations/0/target_path",
            json!("event.ecspect.ticket_observation.record_uid"),
        ),
        (
            "/enumerations/0/target_label_path",
            json!("event.ecspect.ticket_observation.binding"),
        ),
        (
            "/enumerations/0/target_unmapped_path",
            json!("event.ecspect.ticket_observation.record_title"),
        ),
        ("/enumerations/0/source_label_field", json!("title")),
        (
            "/enumerations/0/known_values/0/target_value",
            json!("invented"),
        ),
        ("/enumerations/0/known_values/1/source_id", json!(1)),
        (
            "/enumerations/0/target_validation",
            json!("supplied_context"),
        ),
    ] {
        let mut d = declaration.clone();
        let (parent, key) = pointer
            .rsplit_once('/')
            .ok_or_else(|| Error::Invalid("pointer".into()))?;
        d.pointer_mut(parent)
            .ok_or_else(|| Error::Invalid("parent".into()))?[key] = value;
        assert!(
            compile(&d, &reference, &catalogue, &native).is_err(),
            "{pointer}"
        );
    }
    let mut incomplete = declaration.clone();
    incomplete["enumerations"][0]["known_values"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("table".into()))?
        .pop();
    assert!(compile(&incomplete, &reference, &catalogue, &native).is_err());
    let mut collide = declaration.clone();
    collide["constants"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("constants".into()))?
        .push(json!({"target":"status","value":"new"}));
    assert!(compile(&collide, &reference, &catalogue, &native).is_err());
    for bad in [json!(true), json!(null), json!("false")] {
        let mut r = reference.clone();
        r["objects"]["ticket"]["attributes"]["status"]["is_array"] = bad;
        assert!(compile(&declaration, &r, &catalogue, &native).is_err());
    }
    Ok(())
}
