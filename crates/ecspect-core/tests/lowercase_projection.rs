//! Real pinned-source conversion, including conflicts and unchanged exact input.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn lowercase_projection_preserves_presence_and_refuses_conflicting_context() -> Result<(), Error> {
    let parent = env::var_os("ECSPECT_TEST_RUN")
        .ok_or_else(|| Error::Invalid("explicit owned test directory required".into()))?;
    let f = Fixture(PathBuf::from(parent).join(format!("lowercase-{}", std::process::id())));
    fs::create_dir(&f.0)?;
    for dir in [
        "catalogue",
        "reference/ocsf",
        "reference/ecs",
        "correspondences/native",
    ] {
        fs::create_dir_all(f.0.join(dir))?;
    }
    let maintained = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::copy(
        maintained.join("reference/ocsf/1.9.0.ncl"),
        f.0.join("reference/ocsf/1.9.0.ncl"),
    )?;
    fs::copy(
        maintained.join("crates/ecspect-core/reference/ecs/9.5.0.ncl"),
        f.0.join("reference/ecs/9.5.0.ncl"),
    )?;
    fs::write(
        f.0.join("catalogue/manifest.ncl"),
        r#"{
        format_version=1, ecs_version="9.5.0",
        entries=[{id="records/raw",kind="record",module="raw.ncl"},
            {id="events/dns",kind="event",module="dns.ncl"}]
    }"#,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        r#"{
        record="unclassified",schema={format_version=1,fields={
            "network.application"={cardinality="scalar"}
        }}
    }"#,
    )?;
    fs::write(
        f.0.join("catalogue/dns.ncl"),
        r#"{
        class="dns",domain="network",compatible_event_category=["network"],
        activities=[{name="query"},{name="response"},{name="traffic"}],
        schema={format_version=1,fields={"network.application"={cardinality="scalar"}}}
    }"#,
    )?;
    fs::write(
        f.0.join("correspondences/native/manifest.ncl"),
        r#"{
        format_version=1,entries=[{id="dns.lowercase",file="lowercase.ncl"}]
    }"#,
    )?;
    fs::write(
        f.0.join("correspondences/native/lowercase.ncl"),
        r#"{
        format_version=1,id="dns.lowercase",source={version="1.9.0",
        nickel_sha256="b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee",
        class="dns_activity",class_uid=4003},
        routes=[{source_activities=[0,99],target={kind="record",definition="records/raw"}},
            {source_activities=[1],target={kind="event",definition="events/dns",activity="query",profiles=[]}},
            {source_activities=[2],target={kind="event",definition="events/dns",activity="response",profiles=[]}},
            {source_activities=[6],target={kind="event",definition="events/dns",activity="traffic",profiles=[]}}],
        rules=[{operation="lowercase_string",source_field="app_name",target_path="network.application",
        meaning="Network application identified from traffic, normalized to lowercase per ECS."}]
    }"#,
    )?;
    let catalogue = Catalogue::load(&f.0)?;
    let plan = ConversionPlan::load(&catalogue, "dns.lowercase")?;
    let context = br#"{"event":{"action":"observed"},"process":{"pid":9007199254740993}}"#;
    for (source, wanted) in [
        ("YouTube", "youtube"),
        ("İ", "i\u{307}"),
        ("ΟΣ", "ος"),
        ("", ""),
        (" WebEX ", " webex "),
    ] {
        let raw =
            serde_json::to_vec(&json!({"class_uid":4003,"activity_id":99,"app_name":source}))?;
        let result = plan.project(&raw, context)?;
        assert_eq!(result.original, raw);
        assert_eq!(result.context, context);
        let candidate = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("unexpected refusal: {:?}", result.report)))?;
        let parsed: Value = serde_json::from_str(candidate)?;
        assert_eq!(parsed["network"]["application"], wanted);
        assert!(candidate.contains("9007199254740993"));
        assert_eq!(serde_json::to_value(result.report.rules[0].effect)?, "map");
        assert!(!result.report.complete_source_conversion);
        let same = plan.project(&raw, candidate.as_bytes())?;
        assert!(same.candidate.is_some());
        assert_eq!(
            serde_json::to_value(same.report.rules[0].effect)?,
            "already_present"
        );
    }
    let absent = br#"{"class_uid":4003,"activity_id":99}"#;
    let missing = plan.project(absent, context)?;
    assert!(missing.candidate.is_some());
    assert_eq!(
        serde_json::to_value(missing.report.rules[0].effect)?,
        "absent"
    );
    for bad in [json!(null), json!(true), json!(42), json!([]), json!({})] {
        let raw = serde_json::to_vec(&json!({"class_uid":4003,"activity_id":99,"app_name":bad}))?;
        let result = plan.project(&raw, context)?;
        assert!(result.candidate.is_none());
        assert_eq!(
            serde_json::to_value(&result.report.refusal)?,
            "source_value"
        );
    }
    let raw = br#"{"class_uid":4003,"activity_id":99,"app_name":"YouTube"}"#;
    for value in ["YouTube", "other"] {
        let bad = serde_json::to_vec(
            &json!({"event":{"action":"observed"},"network":{"application":value}}),
        )?;
        let result = plan.project(raw, &bad)?;
        assert!(result.candidate.is_none());
        assert_eq!(
            serde_json::to_value(&result.report.refusal)?,
            "target_conflict"
        );
    }
    let target = br#"{"event":{"action":"observed"},"network":{"application":"youtube"}}"#;
    let result = plan.project(absent, target)?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(&result.report.refusal)?,
        "target_without_source"
    );
    Ok(())
}
