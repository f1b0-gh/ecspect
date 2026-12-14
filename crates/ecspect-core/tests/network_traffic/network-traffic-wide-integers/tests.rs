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
            "wide-integer-constructor-{}-{}",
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
          {"path":"event.ecspect.traffic_test.started_dt","type":"keyword"},
          {"path":"event.ecspect.traffic_test.duration_seconds","type":"long"},
          {"path":"event.ecspect.traffic_test.duration_seconds_decimal","type":"keyword"}
        ]}))?;
        f.write("raw",json!({"record":"unclassified","schema":{"format_version":1,"fields":{
          "event.ecspect.traffic_test":{"cardinality":"array","fields":{"count_ref":{"cardinality":"scalar"},"missed":{"cardinality":"scalar","minimum":0},"label":{"cardinality":"scalar"},"started_millis":{"cardinality":"scalar"},"started_dt":{"cardinality":"scalar"},"duration_seconds":{"cardinality":"scalar","minimum":0},"duration_seconds_decimal":{"cardinality":"scalar","lexical":"nonnegative_integer_decimal","max_length":128}}},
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
fn wide_reference() -> Result<Value, Error> {
    let mut reference = temporal_reference();
    let timespan: Value = serde_json::from_str(include_str!("timespan.json"))?;
    reference["objects"]["counter_fixture"]["attributes"]["duration_secs"] =
        timespan["attributes"]["duration_secs"].clone();
    Ok(reference)
}
fn wide_declaration() -> Value {
    let mut declaration = temporal_declaration();
    declaration["integers"] = json!([{"source":"duration_secs","target":"duration_seconds","decimal":{"target":"duration_seconds_decimal","max_bytes":128}}]);
    declaration
}
#[test]
fn wide_duration_preserves_exact_integer_or_decimal_without_unit_conversion() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let native = f.native()?;
    let plan = SourceOwnedRecordPlan::compile(&wide_declaration(), &wide_reference()?, &native)?;
    for (value, target, expected) in [
        ("0", "duration_seconds", json!(0)),
        (
            "9007199254740993",
            "duration_seconds",
            json!(9007199254740993_i64),
        ),
        ("9223372036854775807", "duration_seconds", json!(i64::MAX)),
        (
            "9223372036854775808",
            "duration_seconds_decimal",
            json!("9223372036854775808"),
        ),
        (
            "1e80",
            "duration_seconds_decimal",
            json!(format!("1{}", "0".repeat(80))),
        ),
    ] {
        let raw = format!("{{\"duration_secs\":{value},\"start_time\":1000}}");
        let source = RawDocument::parse(raw.as_bytes())?;
        let context = RawDocument::parse(
            br#"{"network":{"bytes":[5]},"event":{"sequence":9007199254740993}}"#,
        )?;
        let r = plan
            .project(source.root(), &context)
            .map_err(|e| invalid(&format!("wide construction: {e:?}")))?;
        let v: Value = serde_json::from_str(&r.candidate)?;
        assert_eq!(
            v["event"]["ecspect"]["traffic_test"][0],
            json!({target:expected,"started_millis":1000})
        );
        assert_eq!(v["event"]["sequence"], 9007199254740993_i64);
        assert_eq!(v["network"]["bytes"], json!([5]));
        assert!(r.fields.iter().any(|p| p.source == "/duration_secs"
            && p.target == format!("/event/ecspect/traffic_test/0/{target}")));
        let original = RawDocument::parse(r.candidate.as_bytes())?;
        assert!(native.validate(&original).structure_valid());
        assert_eq!(
            plan.project(source.root(), &original)
                .map_err(|e| invalid(&format!("wide replay: {e:?}")))?
                .candidate,
            r.candidate
        );
    }
    Ok(())
}
#[test]
fn wide_duration_rejects_fractions_bad_values_expansion_and_negative_duration_atomically()
-> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let native = f.native()?;
    let plan = SourceOwnedRecordPlan::compile(&wide_declaration(), &wide_reference()?, &native)?;
    let context = RawDocument::parse(br#"{"network":{"bytes":[5]}}"#)?;
    for value in [
        "null",
        "true",
        "[]",
        "{}",
        "\"7\"",
        "1.25",
        "1e200",
        "-1",
        "-9223372036854775809",
    ] {
        let raw = format!("{{\"bytes\":9,\"duration_secs\":{value}}}");
        let source = RawDocument::parse(raw.as_bytes())?;
        assert!(
            plan.project(source.root(), &context).is_err(),
            "accepted {value}"
        );
    }
    assert_eq!(context.write_compact()?, r#"{"network":{"bytes":[5]}}"#);
    let source = RawDocument::parse(br#"{"duration_secs":1}"#)?;
    let both=RawDocument::parse(br#"{"event":{"reference":"/event/ecspect/traffic_test/0","ecspect":{"traffic_test":[{"duration_seconds":1,"duration_seconds_decimal":"1"}]}}}"#)?;
    assert!(plan.project(source.root(), &both).is_err());
    Ok(())
}
#[test]
fn wide_duration_admission_keeps_source_width_target_types_and_destinations_exclusive()
-> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let native = f.native()?;
    for kind in ["long_t", "float_t", "string_t"] {
        let mut reference = wide_reference()?;
        reference["objects"]["counter_fixture"]["attributes"]["duration_secs"]["type"] =
            json!(kind);
        assert!(SourceOwnedRecordPlan::compile(&wide_declaration(), &reference, &native).is_err());
    }
    for max in [0, 32767] {
        let mut d = wide_declaration();
        d["integers"][0]["decimal"]["max_bytes"] = json!(max);
        assert!(SourceOwnedRecordPlan::compile(&d, &wide_reference()?, &native).is_err());
    }
    for (field, value) in [
        ("source", "bytes"),
        ("target", "label"),
        ("target", "missed"),
        ("target", "started_millis"),
    ] {
        let mut d = wide_declaration();
        d["integers"][0][field] = json!(value);
        assert!(
            SourceOwnedRecordPlan::compile(&d, &wide_reference()?, &native).is_err(),
            "{field}/{value}"
        );
    }
    let mut d = wide_declaration();
    d["integers"][0]["decimal"]["target"] = json!("duration_seconds");
    assert!(SourceOwnedRecordPlan::compile(&d, &wide_reference()?, &native).is_err());
    let mut d = wide_declaration();
    let rule = d["integers"][0].clone();
    d["integers"] = json!([rule, rule]);
    assert!(SourceOwnedRecordPlan::compile(&d, &wide_reference()?, &native).is_err());
    Ok(())
}
#[test]
fn wide_duration_replay_retains_tokens_and_rejects_lossy_or_changed_values() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let native = f.native()?;
    let plan = SourceOwnedRecordPlan::compile(&wide_declaration(), &wide_reference()?, &native)?;
    let context=RawDocument::parse(br#"{"event":{"reference":"/event/ecspect/traffic_test/0","ecspect":{"traffic_test":[{"duration_seconds":9007199254740993e0}]}}}"#)?;
    let source = RawDocument::parse(br#"{"duration_secs":9007199254740993}"#)?;
    let r = plan
        .project(source.root(), &context)
        .map_err(|e| invalid(&format!("wide exact replay: {e:?}")))?;
    assert!(r.candidate.contains("9007199254740993e0"));
    let changed = RawDocument::parse(br#"{"duration_secs":9007199254740992}"#)?;
    assert!(plan.project(changed.root(), &context).is_err());
    let missing = RawDocument::parse(b"{}")?;
    assert!(plan.project(missing.root(), &context).is_err());
    Ok(())
}

#[test]
fn integer_adapter_preserves_signed_long_limits_without_decimal_fallback() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let c = Catalogue::load(&f.0)?;
    let mut record = c.definition("records/raw")?;
    record["schema"]["fields"]["event.ecspect.traffic_test"]["fields"]["duration_seconds"] =
        json!({"cardinality":"scalar"});
    f.write("raw", record)?;
    let native = f.native()?;
    let mut reference = wide_reference()?;
    reference["objects"]["counter_fixture"]["attributes"]["duration_secs"]["type"] =
        json!("long_t");
    let mut declaration = wide_declaration();
    declaration["integers"][0]
        .as_object_mut()
        .ok_or_else(|| invalid("rule"))?
        .remove("decimal");
    let plan = SourceOwnedRecordPlan::compile(&declaration, &reference, &native)?;
    let context = RawDocument::parse(b"{}")?;
    for value in [i64::MIN, 0, i64::MAX] {
        let bytes = serde_json::to_vec(&json!({"duration_secs":value}))?;
        let source = RawDocument::parse(&bytes)?;
        let result = plan
            .project(source.root(), &context)
            .map_err(|e| invalid(&format!("long: {e:?}")))?;
        let v: Value = serde_json::from_str(&result.candidate)?;
        assert_eq!(
            v["event"]["ecspect"]["traffic_test"][0],
            json!({"duration_seconds":value})
        );
    }
    for value in ["9223372036854775808", "-9223372036854775809", "1.5"] {
        let bytes = format!("{{\"duration_secs\":{value}}}");
        let source = RawDocument::parse(bytes.as_bytes())?;
        assert!(plan.project(source.root(), &context).is_err());
    }
    Ok(())
}
#[test]
fn wide_decimal_declared_boundary_is_inclusive() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let native = f.native()?;
    let plan = SourceOwnedRecordPlan::compile(&wide_declaration(), &wide_reference()?, &native)?;
    let context = RawDocument::parse(b"{}")?;
    let source = RawDocument::parse(br#"{"duration_secs":1e127}"#)?;
    let r = plan
        .project(source.root(), &context)
        .map_err(|e| invalid(&format!("128 bytes: {e:?}")))?;
    let v: Value = serde_json::from_str(&r.candidate)?;
    assert_eq!(
        v["event"]["ecspect"]["traffic_test"][0]["duration_seconds_decimal"],
        format!("1{}", "0".repeat(127))
    );
    let too_large = RawDocument::parse(br#"{"duration_secs":1e128}"#)?;
    assert!(matches!(
        plan.project(too_large.root(), &context),
        Err(ecspect_core::conversion::Refusal::OutputLimit)
    ));
    Ok(())
}
fn nested_integer_fixture(f: &Fixture, cap: usize) -> Result<(Value, Value), Error> {
    let catalogue = Catalogue::load(&f.0)?;
    let mut record = catalogue.definition("records/raw")?;
    let mut manifest = json!({"format_version":1,"ecs_version":"9.5.0","entries":[
        {"id":"objects/traffic_test","kind":"extension_object","module":"object.ncl"},
        {"id":"records/raw","kind":"record","module":"raw.ncl"}
    ]});
    let mut reference = wide_reference()?;
    reference["objects"]["unit_span"] = json!({"attributes":{"duration_secs":reference["objects"]["counter_fixture"]["attributes"]["duration_secs"]}});
    let mut declaration = wide_declaration();
    for (child, array) in [("samples", true), ("single", false)] {
        let module = format!("child_{child}");
        manifest["entries"].as_array_mut().ok_or_else(||invalid("entries"))?.push(json!({"id":format!("objects/traffic_{child}"),"kind":"extension_object","module":format!("{module}.ncl")}));
        f.write(&module,json!({"name":format!("traffic_{child}"),"instantiated_as":child,"within":["traffic_test"],"roles":["target"],"fields":[
            {"path":format!("event.ecspect.traffic_test.{child}.duration_seconds"),"type":"long"},
            {"path":format!("event.ecspect.traffic_test.{child}.duration_seconds_decimal"),"type":"keyword"}
        ]}))?;
        record["schema"]["fields"]["event.ecspect.traffic_test"]["fields"][child] = json!({"cardinality":if array {"array"} else {"scalar"},"fields":{"duration_seconds":{"cardinality":"scalar","minimum":0},"duration_seconds_decimal":{"cardinality":"scalar","lexical":"nonnegative_integer_decimal","max_length":cap}}});
        reference["objects"]["counter_fixture"]["attributes"][child] = json!({"type":"object_t","object_type":"unit_span","is_array":array,"requirement":"optional"});
        let mut rule = declaration["integers"][0].clone();
        rule["decimal"]["max_bytes"] = json!(cap);
        declaration["children"].as_array_mut().ok_or_else(||invalid("children"))?.push(json!({"source":child,"target":child,"source_object":"unit_span","array":array,"fields":[],"children":[],"integers":[rule]}));
    }
    f.write("manifest", manifest)?;
    f.write("raw", record)?;
    Ok((reference, declaration))
}
#[test]
fn nested_integer_occurrences_keep_provenance_order_and_atomicity() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let (reference, declaration) = nested_integer_fixture(&f, 128)?;
    let native = f.native()?;
    let plan = SourceOwnedRecordPlan::compile(&declaration, &reference, &native)?;
    let source = RawDocument::parse(br#"{"samples":[{"duration_secs":1},{"duration_secs":9223372036854775808}],"single":{"duration_secs":3}}"#)?;
    let context = RawDocument::parse(br#"{"network":{"bytes":[5]}}"#)?;
    let r = plan
        .project(source.root(), &context)
        .map_err(|e| invalid(&format!("nested: {e:?}")))?;
    let v: Value = serde_json::from_str(&r.candidate)?;
    assert_eq!(
        v["event"]["ecspect"]["traffic_test"][0],
        json!({"samples":[{"duration_seconds":1},{"duration_seconds_decimal":"9223372036854775808"}],"single":{"duration_seconds":3}})
    );
    for (sp, tp) in [
        ("samples/0", "samples/0/duration_seconds"),
        ("samples/1", "samples/1/duration_seconds_decimal"),
        ("single", "single/duration_seconds"),
    ] {
        assert!(
            r.fields
                .iter()
                .any(|p| p.source == format!("/{sp}/duration_secs")
                    && p.target == format!("/event/ecspect/traffic_test/0/{tp}"))
        );
    }
    let original = RawDocument::parse(r.candidate.as_bytes())?;
    assert_eq!(
        plan.project(source.root(), &original)
            .map_err(|e| invalid(&format!("replay: {e:?}")))?
            .candidate,
        r.candidate
    );
    let reordered=RawDocument::parse(br#"{"samples":[{"duration_secs":9223372036854775808},{"duration_secs":1}],"single":{"duration_secs":3}}"#)?;
    assert!(plan.project(reordered.root(), &original).is_err());
    let bad = RawDocument::parse(
        br#"{"bytes":9,"samples":[{"duration_secs":1},{"duration_secs":1.5}]}"#,
    )?;
    assert!(plan.project(bad.root(), &context).is_err());
    assert_eq!(context.write_compact()?, r#"{"network":{"bytes":[5]}}"#);
    Ok(())
}
#[test]
fn multiple_valid_decimal_expansions_share_one_transaction_budget() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let (reference, declaration) = nested_integer_fixture(&f, 32766)?;
    let native = f.native()?;
    let plan = SourceOwnedRecordPlan::compile(&declaration, &reference, &native)?;
    let context = RawDocument::parse(b"{}")?;
    let one = RawDocument::parse(br#"{"samples":[{"duration_secs":1e32765}]}"#)?;
    let result = plan
        .project(one.root(), &context)
        .map_err(|e| invalid(&format!("single expansion: {e:?}")))?;
    let value: Value = serde_json::from_str(&result.candidate)?;
    assert_eq!(
        value["event"]["ecspect"]["traffic_test"][0]["samples"][0]["duration_seconds_decimal"]
            .as_str()
            .ok_or_else(|| invalid("decimal"))?
            .len(),
        32766
    );
    let items = vec![r#"{"duration_secs":1e32765}"#; 33].join(",");
    let bytes = format!("{{\"samples\":[{items}]}}");
    let many = RawDocument::parse(bytes.as_bytes())?;
    assert!(matches!(
        plan.project(many.root(), &context),
        Err(ecspect_core::conversion::Refusal::OutputLimit)
    ));
    assert_eq!(context.write_compact()?, "{}");
    Ok(())
}
