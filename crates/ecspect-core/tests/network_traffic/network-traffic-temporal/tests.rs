//! Constructor qualification, not a complete OCSF traffic mapping.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::SourceOwnedRecordPlan,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
fn nickel(v: &Value) -> Result<String, Error> {
    Ok(match v {
        Value::Object(m) => format!(
            "{{{}}}",
            m.iter()
                .map(|(k, v)| Ok(format!("{}={}", serde_json::to_string(k)?, nickel(v)?)))
                .collect::<Result<Vec<_>, Error>>()?
                .join(",")
        ),
        Value::Array(a) => format!(
            "[{}]",
            a.iter()
                .map(nickel)
                .collect::<Result<Vec<_>, _>>()?
                .join(",")
        ),
        _ => serde_json::to_string(v)?,
    })
}
impl Fixture {
    fn new(carrier: &str, cardinality: &str, value_type: &str) -> Result<Self, Error> {
        let run = env::var_os("ECSPECT_TEST_RUN").map_or_else(env::temp_dir, PathBuf::from);
        let root = run.join(format!(
            "temporal-constructor-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("catalogue"))?;
        let f = Self(root);
        f.write("manifest", json!({"format_version":1,"ecs_version":"9.5.0","entries":[{"id":"objects/traffic_test","kind":"extension_object","module":"object.ncl"},{"id":"records/raw","kind":"record","module":"raw.ncl"}]}))?;
        f.write("object",json!({"name":"traffic_test","instantiated_as":"traffic_test","roles":["target"],"fields":[
          {"path":"event.ecspect.traffic_test.count_ref","type":"keyword"},
          {"path":"event.ecspect.traffic_test.missed","type":"long"},
          {"path":"event.ecspect.traffic_test.label","type":"keyword"},
          {"path":"event.ecspect.traffic_test.started_millis","type":"long"},
          {"path":"event.ecspect.traffic_test.started_dt","type":"keyword"}
        ]}))?;
        f.write("raw",json!({"record":"unclassified","schema":{"format_version":1,"fields":{
          "event.ecspect.traffic_test":{"cardinality":"array","fields":{"count_ref":{"cardinality":"scalar"},"missed":{"cardinality":"scalar","minimum":0},"label":{"cardinality":"scalar"},"started_millis":{"cardinality":"scalar"},"started_dt":{"cardinality":"scalar"}}},
          "event.reference":{"cardinality":"scalar"},
          carrier:{"cardinality":cardinality}
        },"record_references":{
          "owner":{"source":"event.reference","target":"event.ecspect.traffic_test"},
          "count":{"source":{"root":"event.ecspect.traffic_test","descend":[{"field":"count_ref"}]},"target":{"root":carrier,"value_type":value_type}}
        }}}))?;
        Ok(f)
    }
    fn write(&self, name: &str, value: Value) -> Result<(), Error> {
        fs::write(
            self.0.join("catalogue").join(format!("{name}.ncl")),
            nickel(&value)?,
        )?;
        Ok(())
    }
    fn native(&self) -> Result<ValidationPlan, Error> {
        ValidationPlan::compile(
            &Catalogue::load(&self.0)?,
            &Selection::Record {
                definition: "records/raw".into(),
            },
        )
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn reference() -> Value {
    json!({"objects":{"counter_fixture":{"attributes":{"bytes":{"type":"long_t","requirement":"optional"},"missed":{"type":"long_t","requirement":"optional"},"label":{"type":"string_t","requirement":"optional"}}}}})
}
fn declaration(carrier: &str) -> Value {
    json!({"id":"numeric_constructor_test","source_array":false,"source_object":"counter_fixture","target_collection":"event.ecspect.traffic_test","event_reference":"event.reference","event_binding":"owner","companions":[],"children":[],"fields":[
     {"source":"bytes","target":"count_ref","encoding":"nonnegative_long","carrier":carrier,"binding":"count"},
     {"source":"missed","target":"missed","encoding":"nonnegative_long"},
     {"source":"label","target":"label","encoding":"text"}
    ]})
}
fn temporal_reference() -> Value {
    let mut r = reference();
    r["dictionary"] = json!({"types":{"attributes":{"datetime_t":{"type":"string_t"}}}});
    for (field, kind) in [
        ("start_time", "timestamp_t"),
        ("start_time_dt", "datetime_t"),
    ] {
        r["objects"]["counter_fixture"]["attributes"][field] = json!({"type":kind,"is_array":false,"requirement":"optional","description":"The start time of the observation or reporting period.","caption":"Start Time"});
    }
    r["objects"]["counter_fixture"]["attributes"]["start_time_dt"]["profiles"] =
        json!(["datetime"]);
    r
}
fn temporal_declaration() -> Value {
    let mut d = declaration("network.bytes");
    d["timestamps"] = json!([{"source_field":"start_time","source_datetime_field":"start_time_dt","target_millis":"started_millis","target_datetime":"started_dt"}]);
    d
}
#[test]
fn paired_dates_copy_only_supplied_representations_and_keep_offset() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let native = f.native()?;
    let plan =
        SourceOwnedRecordPlan::compile(&temporal_declaration(), &temporal_reference(), &native)?;
    for (raw, expected) in [
        (r#"{}"#, json!({})),
        (r#"{"start_time":-1}"#, json!({"started_millis":-1})),
        (
            r#"{"start_time_dt":"1970-01-01T01:00:01.001+01:00"}"#,
            json!({"started_dt":"1970-01-01T01:00:01.001+01:00"}),
        ),
        (
            r#"{"start_time":1.001e3,"start_time_dt":"1970-01-01T00:00:01.001000Z"}"#,
            json!({"started_millis":1001,"started_dt":"1970-01-01T00:00:01.001000Z"}),
        ),
        (
            r#"{"start_time":-62135596800000}"#,
            json!({"started_millis":-62135596800000_i64}),
        ),
        (
            r#"{"start_time":253402300799999}"#,
            json!({"started_millis":253402300799999_i64}),
        ),
    ] {
        let context = RawDocument::parse(
            br#"{"event":{"sequence":9007199254740993},"network":{"bytes":[8]}}"#,
        )?;
        let source = RawDocument::parse(raw.as_bytes())?;
        let r = plan
            .project(source.root(), &context)
            .map_err(|e| invalid(&format!("paired timestamp construction {raw}: {e:?}")))?;
        let v: Value = serde_json::from_str(&r.candidate)?;
        assert_eq!(v["event"]["ecspect"]["traffic_test"], json!([expected]));
        assert_eq!(v["event"]["sequence"], 9007199254740993_i64);
        assert_eq!(v["network"]["bytes"], json!([8]));
        let replay = RawDocument::parse(r.candidate.as_bytes())?;
        assert!(native.validate(&replay).structure_valid());
        assert_eq!(
            plan.project(source.root(), &replay)
                .map_err(|e| invalid(&format!("date replay: {e:?}")))?
                .candidate,
            r.candidate
        );
    }
    Ok(())
}
#[test]
fn paired_dates_refuse_conflicts_bad_precision_and_invalid_values_atomically() -> Result<(), Error>
{
    let f = Fixture::new("network.bytes", "array", "number")?;
    let native = f.native()?;
    let plan =
        SourceOwnedRecordPlan::compile(&temporal_declaration(), &temporal_reference(), &native)?;
    let context = RawDocument::parse(br#"{"network":{"bytes":[7]}}"#)?;
    for raw in [
        r#"{"bytes":9,"start_time":null}"#,
        r#"{"bytes":9,"start_time":1.1}"#,
        r#"{"bytes":9,"start_time":"1"}"#,
        r#"{"start_time":true}"#,
        r#"{"start_time":9223372036854775808}"#,
        r#"{"start_time":253402300800000}"#,
        r#"{"start_time":-62135596800001}"#,
        r#"{"start_time_dt":null}"#,
        r#"{"start_time_dt":"2026-02-30T00:00:00Z"}"#,
        r#"{"start_time_dt":"1970-01-01T00:00:00.0001Z"}"#,
        r#"{"start_time_dt":"1970-01-01T00:00:00-00:00"}"#,
        r#"{"start_time_dt":"1970-01-01T00:00:60Z"}"#,
        r#"{"start_time_dt":"1970-01-01T00:00:00"}"#,
        r#"{"bytes":9,"start_time":0,"start_time_dt":"1970-01-01T00:00:00.001Z"}"#,
    ] {
        let source = RawDocument::parse(raw.as_bytes())?;
        assert!(
            plan.project(source.root(), &context).is_err(),
            "accepted {raw}"
        );
    }
    assert_eq!(context.write_compact()?, r#"{"network":{"bytes":[7]}}"#);
    Ok(())
}
#[test]
fn paired_dates_require_source_semantics_unique_fields_and_native_target_domains()
-> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let native = f.native()?;
    for (field, value) in [
        ("type", json!("string_t")),
        ("profiles", json!([])),
        ("description", json!("Other time")),
        ("is_array", json!(true)),
        ("requirement", json!(null)),
    ] {
        let mut r = temporal_reference();
        r["objects"]["counter_fixture"]["attributes"]["start_time_dt"][field] = value;
        assert!(
            SourceOwnedRecordPlan::compile(&temporal_declaration(), &r, &native).is_err(),
            "{field}"
        );
    }
    for (field, value) in [
        ("target_millis", "label"),
        ("target_datetime", "missed"),
        ("source_field", "bytes"),
        ("target_millis", "count_ref"),
        ("target_datetime", "started_millis"),
    ] {
        let mut d = temporal_declaration();
        d["timestamps"][0][field] = json!(value);
        assert!(
            SourceOwnedRecordPlan::compile(&d, &temporal_reference(), &native).is_err(),
            "{field}/{value}"
        );
    }
    let mut d = temporal_declaration();
    let pair = d["timestamps"][0].clone();
    d["timestamps"] = json!([pair, pair]);
    assert!(SourceOwnedRecordPlan::compile(&d, &temporal_reference(), &native).is_err());
    // Temporal input must not be accepted as generic unchecked text/numbers.
    let mut d = temporal_declaration();
    d.as_object_mut()
        .ok_or_else(|| invalid("declaration"))?
        .remove("timestamps");
    assert!(SourceOwnedRecordPlan::compile(&d, &temporal_reference(), &native).is_err());
    Ok(())
}
#[test]
fn paired_dates_preserve_original_epoch_tokens_but_reject_extra_or_changed_facts()
-> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let native = f.native()?;
    let plan =
        SourceOwnedRecordPlan::compile(&temporal_declaration(), &temporal_reference(), &native)?;
    let original=br#"{"event":{"reference":"/event/ecspect/traffic_test/0","ecspect":{"traffic_test":[{"started_millis":1e3,"label":"stable"}]}}}"#;
    let context = RawDocument::parse(original)?;
    let source = RawDocument::parse(br#"{"start_time":1000,"label":"stable"}"#)?;
    let r = plan
        .project(source.root(), &context)
        .map_err(|e| invalid(&format!("exact temporal replay: {e:?}")))?;
    assert!(r.candidate.contains("\"started_millis\":1e3"));
    for raw in [
        br#"{"start_time":1001,"label":"stable"}"#.as_slice(),
        br#"{"start_time":1000,"label":"changed"}"#,
        br#"{"start_time":1000}"#,
    ] {
        let source = RawDocument::parse(raw)?;
        assert!(plan.project(source.root(), &context).is_err());
    }
    let missing = RawDocument::parse(br#"{"label":"stable"}"#)?;
    assert!(plan.project(missing.root(), &context).is_err());
    Ok(())
}

fn add_temporal_children(f: &Fixture) -> Result<(), Error> {
    let catalogue = Catalogue::load(&f.0)?;
    let mut record = catalogue.definition("records/raw")?;
    let mut manifest = json!({"format_version":1,"ecs_version":"9.5.0","entries":[
        {"id":"objects/traffic_test","kind":"extension_object","module":"object.ncl"},
        {"id":"records/raw","kind":"record","module":"raw.ncl"}
    ]});
    for (child, shape) in [("samples", "array"), ("single", "scalar")] {
        let module = format!("child_{child}");
        manifest["entries"].as_array_mut().ok_or_else(||invalid("entries"))?.push(json!({"id":format!("objects/traffic_{child}"),"kind":"extension_object","module":format!("{module}.ncl")}));
        f.write(&module,json!({"name":format!("traffic_{child}"),"instantiated_as":child,"within":["traffic_test"],"roles":["target"],"fields":[
            {"path":format!("event.ecspect.traffic_test.{child}.started_millis"),"type":"long"},
            {"path":format!("event.ecspect.traffic_test.{child}.started_dt"),"type":"keyword"}
        ]}))?;
        record["schema"]["fields"]["event.ecspect.traffic_test"]["fields"][child] = json!({"cardinality":shape,"fields":{"started_millis":{"cardinality":"scalar"},"started_dt":{"cardinality":"scalar"}}});
    }
    f.write("manifest", manifest)?;
    f.write("raw", record)?;
    Ok(())
}
#[test]
fn paired_dates_keep_nested_occurrences_provenance_and_atomicity() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    add_temporal_children(&f)?;
    let native = f.native()?;
    let mut reference = temporal_reference();
    reference["objects"]["time_window"] = json!({"attributes":{
        "start_time":reference["objects"]["counter_fixture"]["attributes"]["start_time"],
        "start_time_dt":reference["objects"]["counter_fixture"]["attributes"]["start_time_dt"]
    }});
    let mut declaration = temporal_declaration();
    for (field, array) in [("samples", true), ("single", false)] {
        reference["objects"]["counter_fixture"]["attributes"][field] = json!({"type":"object_t","object_type":"time_window","is_array":array,"requirement":"optional"});
        let pair = declaration["timestamps"][0].clone();
        declaration["children"].as_array_mut().ok_or_else(||invalid("children"))?.push(json!({"source":field,"target":field,"source_object":"time_window","array":array,"fields":[],"children":[],"timestamps":[pair]}));
    }
    let plan = SourceOwnedRecordPlan::compile(&declaration, &reference, &native)?;
    let raw=br#"{"samples":[{"start_time":1},{"start_time":2,"start_time_dt":"1970-01-01T00:00:00.002Z"}],"single":{"start_time":3}}"#;
    let source = RawDocument::parse(raw)?;
    let context = RawDocument::parse(b"{}")?;
    let r = plan
        .project(source.root(), &context)
        .map_err(|e| invalid(&format!("nested timestamps: {e:?}")))?;
    let result: Value = serde_json::from_str(&r.candidate)?;
    assert_eq!(
        result["event"]["ecspect"]["traffic_test"][0],
        json!({"samples":[{"started_millis":1},{"started_millis":2,"started_dt":"1970-01-01T00:00:00.002Z"}],"single":{"started_millis":3}})
    );
    for (s, t) in [
        (
            "/samples/0/start_time",
            "/event/ecspect/traffic_test/0/samples/0/started_millis",
        ),
        (
            "/samples/1/start_time",
            "/event/ecspect/traffic_test/0/samples/1/started_millis",
        ),
        (
            "/single/start_time",
            "/event/ecspect/traffic_test/0/single/started_millis",
        ),
    ] {
        assert!(r.fields.iter().any(|p| p.source == s && p.target == t));
    }
    let original = RawDocument::parse(r.candidate.as_bytes())?;
    let mut reordered: Value = serde_json::from_slice(raw)?;
    reordered["samples"]
        .as_array_mut()
        .ok_or_else(|| invalid("samples"))?
        .reverse();
    let bytes = serde_json::to_vec(&reordered)?;
    let reordered = RawDocument::parse(&bytes)?;
    assert!(plan.project(reordered.root(), &original).is_err());
    let bad=RawDocument::parse(br#"{"samples":[{"start_time":1},{"start_time":2,"start_time_dt":"1970-01-01T00:00:00.003Z"}]}"#)?;
    assert!(plan.project(bad.root(), &context).is_err());
    assert_eq!(context.write_compact()?, "{}");
    Ok(())
}
#[test]
fn paired_dates_enforce_required_members_and_at_least_one_without_inference() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let native = f.native()?;
    let context = RawDocument::parse(b"{}")?;
    for (required, good, bad) in [
        (
            "start_time",
            r#"{"start_time":0}"#,
            r#"{"start_time_dt":"1970-01-01T00:00:00Z"}"#,
        ),
        (
            "start_time_dt",
            r#"{"start_time_dt":"1970-01-01T00:00:00Z"}"#,
            r#"{"start_time":0}"#,
        ),
    ] {
        let mut reference = temporal_reference();
        reference["objects"]["counter_fixture"]["attributes"][required]["requirement"] =
            json!("required");
        let p = SourceOwnedRecordPlan::compile(&temporal_declaration(), &reference, &native)?;
        let good = RawDocument::parse(good.as_bytes())?;
        assert!(p.project(good.root(), &context).is_ok());
        let bad = RawDocument::parse(bad.as_bytes())?;
        assert!(p.project(bad.root(), &context).is_err());
    }
    let mut reference = temporal_reference();
    reference["objects"]["counter_fixture"]["constraints"] =
        json!({"at_least_one":["start_time","start_time_dt"]});
    let p = SourceOwnedRecordPlan::compile(&temporal_declaration(), &reference, &native)?;
    let empty = RawDocument::parse(b"{}")?;
    assert!(p.project(empty.root(), &context).is_err());
    let present = RawDocument::parse(br#"{"start_time":0}"#)?;
    assert!(p.project(present.root(), &context).is_ok());
    Ok(())
}
#[test]
fn paired_dates_obey_native_constraints_before_publication() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let mut record = Catalogue::load(&f.0)?.definition("records/raw")?;
    record["schema"]["fields"]["event.ecspect.traffic_test"]["fields"]["started_millis"]["maximum"] =
        json!(0);
    f.write("raw", record)?;
    let native = f.native()?;
    let p =
        SourceOwnedRecordPlan::compile(&temporal_declaration(), &temporal_reference(), &native)?;
    let context = RawDocument::parse(b"{}")?;
    let good = RawDocument::parse(br#"{"start_time":0}"#)?;
    assert!(p.project(good.root(), &context).is_ok());
    let bad = RawDocument::parse(br#"{"bytes":8,"start_time":1}"#)?;
    assert!(matches!(
        p.project(bad.root(), &context),
        Err(ecspect_core::conversion::Refusal::TargetInvalid)
    ));
    Ok(())
}
#[test]
fn paired_dates_bound_pairs_and_refuse_overlapping_child_targets() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let cat = Catalogue::load(&f.0)?;
    let mut object = cat.definition("objects/traffic_test")?;
    let mut record = cat.definition("records/raw")?;
    for i in 0..9 {
        for (suffix, kind) in [("millis", "long"), ("dt", "keyword")] {
            let field = format!("slot{i}_{suffix}");
            object["fields"]
                .as_array_mut()
                .ok_or_else(|| invalid("fields"))?
                .push(json!({"path":format!("event.ecspect.traffic_test.{field}"),"type":kind}));
            record["schema"]["fields"]["event.ecspect.traffic_test"]["fields"][field] =
                json!({"cardinality":"scalar"});
        }
    }
    f.write("object", object)?;
    f.write("raw", record)?;
    let native = f.native()?;
    for count in [8, 9] {
        let mut r = reference();
        let mut d = declaration("network.bytes");
        d["timestamps"] = json!([]);
        r["dictionary"] = temporal_reference()["dictionary"].clone();
        for i in 0..count {
            let epoch = format!("time{i}");
            let dt = format!("{epoch}_dt");
            r["objects"]["counter_fixture"]["attributes"][&epoch] = temporal_reference()["objects"]
                ["counter_fixture"]["attributes"]["start_time"]
                .clone();
            r["objects"]["counter_fixture"]["attributes"][&dt] =
                temporal_reference()["objects"]["counter_fixture"]["attributes"]["start_time_dt"]
                    .clone();
            d["timestamps"].as_array_mut().ok_or_else(||invalid("pairs"))?.push(json!({"source_field":epoch,"source_datetime_field":dt,"target_millis":format!("slot{i}_millis"),"target_datetime":format!("slot{i}_dt")}));
        }
        assert_eq!(
            SourceOwnedRecordPlan::compile(&d, &r, &native).is_ok(),
            count == 8
        );
    }
    let mut d = temporal_declaration();
    d["timestamps"][0]["target_datetime"] = json!("started_millis.child");
    assert!(SourceOwnedRecordPlan::compile(&d, &temporal_reference(), &native).is_err());
    Ok(())
}
