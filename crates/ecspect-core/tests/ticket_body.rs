//! Shared body mechanics: constants, text arrays, URL policy and ATT&CK regression.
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
#[test]
fn record_bodies_preserve_text_arrays_and_conditionally_link_untagged_urls() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/findings/finding".into(),
            activity: "open".into(),
            profiles: vec!["profiles/findings/original_size_primary".into()],
        },
    )?;
    let mut reference = json!({"objects":{"body_probe":{"attributes":{
    "uid":{"type":"string_t","requirement":"required"},
    "src_url":{"type":"url_t","requirement":"optional"},
    "details":{"type":"string_t","is_array":true,"requirement":"optional"}
    }}}});
    reference["dictionary"] = json!({"types":{"attributes":{"url_t":serde_json::from_str::<Value>(include_str!("../../../fixtures/conversion/tickets/url-type.json"))?}}});
    let declaration = json!({"id":"body_probe","source_array":false,"source_object":"body_probe",
 "target_collection":"event.ecspect.ticket_observation","event_reference":"event.ecspect.finding_context.ticket_ref","event_binding":"finding_ticket_ref","companions":[],"children":[],
 "constants":[{"target":"binding","value":"foreign_record"},{"target":"url.binding","value":"source_url","when_present":"src_url"}],
 "fields":[{"source":"uid","target":"record_uid","encoding":"text"},{"source":"details","target":"status_details","encoding":"text_array"},{"source":"src_url","target":"url.value_ref","encoding":"url","carrier":"url.original","binding":"foreign_ticket_source_url","url_policy":"untagged"}]});
    let plan = SourceOwnedRecordPlan::compile(&declaration, &reference, &native)?;
    let base = include_bytes!("../../../fixtures/conversion/tickets/context.json");
    let context = RawDocument::parse(base)?;
    let project = |raw: &Value, ctx: &Value| -> Result<(String, Vec<(String, String)>), Error> {
        let raw = serde_json::to_vec(raw)?;
        let ctx = serde_json::to_vec(ctx)?;
        let r = plan
            .project(RawDocument::parse(&raw)?.root(), &RawDocument::parse(&ctx)?)
            .map_err(|e| Error::Invalid(format!("projection: {e:?}")))?;
        Ok((
            r.candidate,
            r.fields.into_iter().map(|p| (p.source, p.target)).collect(),
        ))
    };
    let base_value: Value = serde_json::from_slice(base)?;
    let full =
        json!({"uid":"A","src_url":"https://support.example/A","details":["","étape 1","étape 1"]});
    let (result, pairs) = project(&full, &base_value)?;
    let value: Value = serde_json::from_str(&result)?;
    assert_eq!(
        value["url"],
        json!([{"original":"https://support.example/A"}])
    );
    assert_eq!(
        value["event"]["ecspect"]["ticket_observation"],
        json!([{"binding":"foreign_record","record_uid":"A","url":{"binding":"source_url","value_ref":"/url/0/original"},"status_details":["","étape 1","étape 1"]}])
    );
    assert!(pairs.contains(&(
        "/src_url".into(),
        "/event/ecspect/ticket_observation/0/url/value_ref".into()
    )));
    assert!(pairs.contains(&(
        "/src_url".into(),
        "/event/ecspect/ticket_observation/0/url/binding".into()
    )));
    assert_eq!(project(&full, &value)?.0, result);
    for input in [json!({"uid":"A"}), json!({"uid":"A","details":[]})] {
        let (r, _) = project(&input, &base_value)?;
        let v: Value = serde_json::from_str(&r)?;
        assert!(v.get("url").is_none());
        assert!(
            v["event"]["ecspect"]["ticket_observation"][0]
                .get("url")
                .is_none()
        );
        if input.get("details").is_some() {
            assert_eq!(
                v["event"]["ecspect"]["ticket_observation"][0]["status_details"],
                json!([])
            );
        }
    }
    for input in [
        json!({"uid":"A","src_url":null}),
        json!({"uid":"A","details":null}),
        json!({"uid":"A","details":"x"}),
        json!({"uid":"A","details":[1]}),
        json!({"uid":"A","details":vec!["";4097]}),
        json!({"uid":"A","details":["x".repeat(1024*1024)]}),
    ] {
        let raw = serde_json::to_vec(&input)?;
        assert!(
            plan.project(
                RawDocument::parse_with_limits(
                    &raw,
                    ecspect_core::raw_document::Limits {
                        max_bytes: 2 * 1024 * 1024,
                        ..Default::default()
                    }
                )?
                .root(),
                &context
            )
            .is_err()
        );
    }
    let mut scalar = base_value.clone();
    scalar["url"] = json!({"original":"https://support.example/A"});
    let (r, _) = project(&full, &scalar)?;
    let v: Value = serde_json::from_str(&r)?;
    assert_eq!(v["url"], scalar["url"]);
    assert_eq!(
        v["event"]["ecspect"]["ticket_observation"][0]["url"]["value_ref"],
        "/url/original"
    );
    scalar["url"] = json!({"original":"unrelated"});
    assert!(project(&full, &scalar).is_err());
    let mut tagged = base_value.clone();
    tagged["url"] = json!([{"original":"https://support.example/A","ecspect":{"context":{"role":"observed_original_url"}}}]);
    let (r, _) = project(&full, &tagged)?;
    let v: Value = serde_json::from_str(&r)?;
    assert_eq!(v["url"][0], tagged["url"][0]);
    assert_eq!(v["url"][1], json!({"original":"https://support.example/A"}));
    assert_eq!(
        v["event"]["ecspect"]["ticket_observation"][0]["url"]["value_ref"],
        "/url/1/original"
    );
    for (pointer, value) in [
        ("/constants/1/target", json!("url")),
        ("/constants/1/when_present", json!("missing")),
        ("/constants/0/value", json!("invented")),
        ("/fields/1/target", json!("record_uid")),
        ("/fields/2/target", json!("url.binding")),
        ("/fields/0/url_policy", json!("untagged")),
    ] {
        let mut d = declaration.clone();
        let (parent, key) = pointer
            .rsplit_once('/')
            .ok_or_else(|| Error::Invalid("pointer".into()))?;
        d.pointer_mut(parent)
            .ok_or_else(|| Error::Invalid("parent".into()))?[key] = value;
        assert!(
            SourceOwnedRecordPlan::compile(&d, &reference, &native).is_err(),
            "{pointer}"
        );
    }
    // The default URL policy must retain existing ATT&CK/D3FEND behavior.
    let mut attack_reference: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/tickets/attack-regression/source-reference.json"
    ))?;
    attack_reference["dictionary"] = reference["dictionary"].clone();
    let attack_declaration: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/tickets/attack-regression/declaration.json"
    ))?;
    let attack = SourceOwnedRecordPlan::compile(
        &attack_declaration["source_owned_groups"][0]["records"],
        &attack_reference,
        &native,
    )?;
    let attack_source = RawDocument::parse(include_bytes!(
        "../../../fixtures/conversion/tickets/attack-regression/source.json"
    ))?;
    let legacy = attack
        .project(attack_source.root(), &context)
        .map_err(|e| Error::Invalid(format!("legacy attack: {e:?}")))?;
    let legacy_value: Value = serde_json::from_str(&legacy.candidate)?;
    let legacy_expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/tickets/attack-regression/expected.json"
    ))?;
    for path in ["/event/ecspect/attacks", "/threat", "/url"] {
        assert_eq!(
            legacy_value.pointer(path),
            legacy_expected.pointer(path),
            "{path}"
        );
    }
    assert_eq!(
        attack
            .project(
                attack_source.root(),
                &RawDocument::parse(legacy.candidate.as_bytes())?
            )
            .map_err(|e| Error::Invalid(format!("legacy replay: {e:?}")))?
            .candidate,
        legacy.candidate
    );
    Ok(())
}
