//! Packet source presence, unknown activities and reported-label preservation.
use ecspect_core::{
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, path::PathBuf};

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect()
}

fn accepted(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    expected: &Value,
    label: &str,
) -> Result<Value, Box<dyn Error>> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&context),
    };
    let result = plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&proof))?;
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| format!("{label} refused: {:?}", result.report.refusal))?;
    assert_eq!(
        &serde_json::from_str::<Value>(candidate)?,
        expected,
        "{label}"
    );
    assert!(
        result
            .report
            .target_validation
            .as_ref()
            .is_some_and(|v| v.structure_valid())
    );
    let report = serde_json::to_value(&result.report)?;
    if label != "reported noncanonical caption" {
        assert!(
            report.get("source_advisories").is_none(),
            "unexpected warning: {label}"
        );
    }
    Ok(report)
}

#[test]
fn packet_presence_unknown_activities_and_reported_labels() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folder = root.join("fixtures/conversion/packet");
    let fixture: Value = serde_json::from_slice(&fs::read(folder.join("fixture.json"))?)?;
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.dhcp_activity.packet_list")?;
    let context = &fixture["context"];
    for source in [
        json!({"class_uid":4004,"activity_id":1}),
        json!({"class_uid":4004,"activity_id":1,"packet_list":[]}),
    ] {
        accepted(
            &plan,
            &source,
            context,
            context,
            "absent or empty packet list",
        )?;
    }
    for (label, packet, output) in [
        (
            "minimal empty payload",
            json!({"value":""}),
            json!({"payload":""}),
        ),
        (
            "label without code",
            json!({"value":"raw","encoding":"Reported encoding"}),
            json!({"payload":"raw","payload_encoding_label":"Reported encoding"}),
        ),
        (
            "code without label",
            json!({"value":"AQID","encoding_id":1}),
            json!({"payload":"AQID","payload_encoding":"base64"}),
        ),
    ] {
        let source = json!({"class_uid":4004,"activity_id":1,"packet_list":[packet]});
        let mut expected = context.clone();
        expected["event"]["ecspect"]["packet"]
            .as_array_mut()
            .ok_or("packet context")?
            .push(output);
        accepted(&plan, &source, context, &expected, label)?;
    }
    println!("five packet presence/optional-member cases pass");

    for (activity, reason) in [(0, "unknown_value"), (99, "unsupported")] {
        let mut unknown = context.clone();
        unknown["ecspect"] =
            json!({"normalization":{"unmapped":[{"source_field":"activity_id","reason":reason}]}});
        let event = unknown["event"].as_object_mut().ok_or("event context")?;
        event.remove("category");
        event.insert("action".into(), json!("independently reported operation"));
        let source =
            json!({"class_uid":4004,"activity_id":activity,"packet_list":[{"value":"opaque"}]});
        let mut expected = unknown.clone();
        expected["event"]["ecspect"]["packet"]
            .as_array_mut()
            .ok_or("packet context")?
            .push(json!({"payload":"opaque"}));
        accepted(
            &plan,
            &source,
            &unknown,
            &expected,
            "unknown activity retains packet and explicit action",
        )?;
    }
    println!("both unknown activities preserve packets and explicit action without invented class");

    // Source captions are recommended wording; retain a producer's reported
    // sibling without changing the known ID's meaning or silently erasing it.
    let source = json!({"class_uid":4004,"activity_id":1,"packet_list":[{
        "value":"AQID","encoding_id":1,"encoding":"Vendor Base64 caption"
    }]});
    let mut expected = context.clone();
    expected["event"]["ecspect"]["packet"].as_array_mut().ok_or("packet context")?.push(json!({
        "payload":"AQID","payload_encoding":"base64","payload_encoding_label":"Vendor Base64 caption"
    }));
    let report = accepted(
        &plan,
        &source,
        context,
        &expected,
        "reported noncanonical caption",
    )?;
    let warnings = report["source_advisories"]
        .as_array()
        .ok_or("missing advisory list")?;
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0]["id"], "enum_label_differs_from_caption");
    assert_eq!(warnings[0]["source_object"], "packet");
    assert_eq!(warnings[0]["source_pointer"], "/packet_list/0/encoding");
    assert_eq!(
        warnings[0]["source_reference"],
        "/objects/packet/attributes/encoding_id/enum/1"
    );
    assert_eq!(
        warnings[0]["related_fields"],
        json!(["encoding_id", "encoding"])
    );
    assert!(!serde_json::to_string(warnings)?.contains("Vendor Base64 caption"));
    assert!(report["fresh_records"].get("source_advisories").is_none());
    println!("reported caption retained independently of normalized encoding");
    Ok(())
}
