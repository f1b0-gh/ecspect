//! Constructor qualification, not a complete OCSF traffic mapping.
use super::*;
use crate::{catalogue::Catalogue, validation::Selection};
use serde_json::json;
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);

#[test]
fn nested_child_targets_preserve_sibling_fields_and_canonical_pointers() -> Result<(), Error> {
    let node = |source: &str, target: &str, children| Node {
        omissions: None,
        geographic: None,
        advisories: Vec::new(),
        integers: Vec::new(),
        timestamps: Vec::new(),
        enumerations: Vec::new(),
        constants: Vec::new(),
        fields: vec![PreparedField {
            field: Field {
                carrier_shape: CarrierShape::Array,
                source: source.into(),
                target: target.into(),
                encoding: Encoding::Text,
                carrier: None,
                binding: None,
                url_policy: None,
            },
            reference: None,
        }],
        targets: BTreeSet::from([target.to_owned()]),
        children,
    };
    let mut root = node(
        "uid",
        "user.uid",
        vec![PreparedChild {
            source: "account".into(),
            target: "user.account".into(),
            array: false,
            flatten: false,
            node: node("uid", "uid", Vec::new()),
        }],
    );
    root.integers = serde_json::from_value(json!([{
        "source":"score","target":"user.score_as_reported",
        "decimal":{"target":"user.score_as_reported_decimal","max_bytes":64}
    }]))?;
    for (token, score_field, score_value) in [
        (
            "9007199254740993",
            "score_as_reported",
            json!(9_007_199_254_740_993_i64),
        ),
        (
            "9223372036854775808",
            "score_as_reported_decimal",
            json!("9223372036854775808"),
        ),
    ] {
        let input =
            format!(r#"{{"uid":"user-7","account":{{"uid":"account-9"}},"score":{token}}}"#);
        let source = RawDocument::parse(input.as_bytes())?;
        let expected =
            json!({"user":{"uid":"user-7","account":{"uid":"account-9"},score_field:score_value}});
        let bytes = serde_json::to_vec(&expected)?;
        let prior = RawDocument::parse(&bytes)?;
        for original in [None, Some(prior.root())] {
            let mut work = Construction {
                exact_fields: Vec::new(),
                advisories: Vec::new(),
                original: prior.root(),
                pools: BTreeMap::new(),
                scalars: BTreeMap::new(),
                urls: urls::Pool::new(prior.root()),
                fields: Vec::new(),
                references: Vec::new(),
                budget: BUDGET,
                records: 0,
            };
            let result = root
                .project(
                    source.root(),
                    original,
                    "/assignee",
                    "/observation/0",
                    &mut work,
                )
                .map_err(|reason| invalid(&format!("nested child projection: {reason:?}")))?;
            assert_eq!(result, expected);
            assert!(work.fields.iter().any(|pair| {
                pair.source == "/assignee/score"
                    && pair.target == format!("/observation/0/user/{score_field}")
            }));
            assert!(work.fields.iter().any(|pair| {
                pair.source == "/assignee/account/uid"
                    && pair.target == "/observation/0/user/account/uid"
            }));
        }
    }
    Ok(())
}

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
            "numeric-constructor-{}-{}",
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
          {"path":"event.ecspect.traffic_test.flag","type":"boolean"}
        ]}))?;
        f.write("raw",json!({"record":"unclassified","schema":{"format_version":1,"fields":{
          "event.ecspect.traffic_test":{"cardinality":"array","fields":{"count_ref":{"cardinality":"scalar"},"missed":{"cardinality":"scalar","minimum":0},"label":{"cardinality":"scalar"},"flag":{"cardinality":"scalar"}}},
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

#[test]
fn source_owned_inline_values_keep_false_and_exact_pinned_enum_codes() -> Result<(), Error> {
    let fixture = Fixture::new("network.bytes", "array", "number")?;
    let native = fixture.native()?;
    let source = json!({"objects":{"counter_fixture":{"attributes":{
        "flag":{"type":"boolean_t","requirement":"optional"},
        "code":{"type":"integer_t","requirement":"optional","enum":{
            "0":{"caption":"Unknown"},"99":{"caption":"Other"}
        }}
    }}}});
    let mut spec = declaration("network.bytes");
    spec["fields"] = json!([
        {"source":"flag","target":"flag","encoding":"boolean"},
        {"source":"code","target":"missed","encoding":"pinned_enum_code"}
    ]);
    let plan = SourceOwnedRecordPlan::compile(&spec, &source, &native)?;
    let context = RawDocument::parse(b"{}")?;
    let raw = RawDocument::parse(br#"{"flag":false,"code":99}"#)?;
    let projected = plan
        .project(raw.root(), &context)
        .map_err(|reason| invalid(&format!("inline construction: {reason:?}")))?;
    let output: Value = serde_json::from_str(&projected.candidate)?;
    assert_eq!(
        output["event"]["ecspect"]["traffic_test"],
        json!([{"flag":false,"missed":99}])
    );
    for bytes in [
        br#"{"flag":0,"code":99}"#.as_slice(),
        br#"{"flag":true,"code":98}"#,
    ] {
        let raw = RawDocument::parse(bytes)?;
        assert!(matches!(
            plan.project(raw.root(), &context),
            Err(Refusal::SourceValue)
        ));
    }
    spec["fields"][0]["target"] = json!("label");
    assert!(SourceOwnedRecordPlan::compile(&spec, &source, &native).is_err());
    Ok(())
}

#[test]
fn numeric_constructor_appends_exact_values_and_replays_without_reindexing() -> Result<(), Error> {
    let fixture = Fixture::new("network.bytes", "array", "number")?;
    let native = fixture.native()?;
    let plan =
        SourceOwnedRecordPlan::compile(&declaration("network.bytes"), &reference(), &native)?;
    let context = RawDocument::parse(
        br#"{"network":{"bytes":[1e3,-0.00,1000]},"event":{"sequence":9007199254740993}}"#,
    )?;
    let source =
        RawDocument::parse(br#"{"bytes":9007199254740993,"missed":0,"label":"observation"}"#)?;
    let result = plan
        .project(source.root(), &context)
        .map_err(|e| invalid(&format!("numeric construction: {e:?}")))?;
    let actual: Value = serde_json::from_str(&result.candidate)?;
    assert_eq!(
        actual,
        json!({"network":{"bytes":[1000.0,-0.0,1000,9007199254740993_i64]},"event":{"sequence":9007199254740993_i64,"ecspect":{"traffic_test":[{"count_ref":"/network/bytes/3","missed":0,"label":"observation"}]},"reference":"/event/ecspect/traffic_test/0"}})
    );
    assert!(
        result
            .candidate
            .contains("[1e3,-0.00,1000,9007199254740993]")
    );
    let replay = RawDocument::parse(result.candidate.as_bytes())?;
    assert_eq!(
        plan.project(source.root(), &replay)
            .map_err(|e| invalid(&format!("replay: {e:?}")))?
            .candidate,
        result.candidate
    );
    assert!(native.validate(&replay).structure_valid());
    let changed =
        RawDocument::parse(br#"{"bytes":9007199254740992,"missed":0,"label":"observation"}"#)?;
    assert!(matches!(
        plan.project(changed.root(), &replay),
        Err(Refusal::TargetConflict)
    ));
    Ok(())
}
#[test]
fn numeric_constructor_reuses_first_exact_pool_value_and_keeps_number_tokens() -> Result<(), Error>
{
    let f = Fixture::new("network.bytes", "array", "number")?;
    let n = f.native()?;
    let p = SourceOwnedRecordPlan::compile(&declaration("network.bytes"), &reference(), &n)?;
    for (value, index) in [("1000", 0), ("0", 1), ("9223372036854775807", 3)] {
        let c =
            RawDocument::parse(br#"{"network":{"bytes":[1e3,-0.00,1000,9223372036854775807]}}"#)?;
        let raw = format!("{{\"bytes\":{value}}}");
        let s = RawDocument::parse(raw.as_bytes())?;
        let r = p
            .project(s.root(), &c)
            .map_err(|e| invalid(&format!("reuse: {e:?}")))?;
        let result: Value = serde_json::from_str(&r.candidate)?;
        assert_eq!(
            result["event"]["ecspect"]["traffic_test"][0]["count_ref"],
            format!("/network/bytes/{index}")
        );
        assert!(r.candidate.contains("[1e3,-0.00,1000,9223372036854775807]"));
    }
    Ok(())
}
#[test]
fn numeric_constructor_refuses_invalid_numbers_and_wrong_context_atomically() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let n = f.native()?;
    let p = SourceOwnedRecordPlan::compile(&declaration("network.bytes"), &reference(), &n)?;
    let context = RawDocument::parse(br#"{"network":{"bytes":[7]}}"#)?;
    for value in [
        "-1",
        "1.5",
        "9223372036854775808",
        "null",
        "true",
        "\"7\"",
        "[]",
        "{}",
    ] {
        let raw = format!("{{\"bytes\":8,\"missed\":{value}}}");
        let s = RawDocument::parse(raw.as_bytes())?;
        assert!(
            p.project(s.root(), &context).is_err(),
            "invalid inline count {value}"
        );
        let raw = format!("{{\"bytes\":{value},\"missed\":8}}");
        let s = RawDocument::parse(raw.as_bytes())?;
        assert!(
            p.project(s.root(), &context).is_err(),
            "invalid referenced count {value}"
        );
    }
    let source = RawDocument::parse(br#"{"bytes":8}"#)?;
    for bad in [
        r#"{"network":{"bytes":["7"]}}"#,
        r#"{"network":{"bytes":[1.5]}}"#,
        r#"{"network":{"bytes":7}}"#,
        r#"{"event":{"reference":"/event/ecspect/traffic_test/99"}}"#,
    ] {
        let c = RawDocument::parse(bad.as_bytes())?;
        assert!(p.project(source.root(), &c).is_err(), "{bad}");
    }
    assert_eq!(
        compact(context.root()).map_err(|e| invalid(&format!("context: {e:?}")))?,
        r#"{"network":{"bytes":[7]}}"#
    );
    Ok(())
}
#[test]
fn numeric_constructor_admission_checks_carrier_shape_type_and_binding() -> Result<(), Error> {
    for (carrier, shape, kind) in [
        ("network.bytes", "scalar", "number"),
        ("event.risk_score", "array", "number"),
        ("network.protocol", "array", "string"),
        ("network.bytes", "array", "string"),
    ] {
        let f = Fixture::new(carrier, shape, kind)?;
        let Ok(n) = f.native() else {
            continue;
        };
        assert!(
            SourceOwnedRecordPlan::compile(&declaration(carrier), &reference(), &n).is_err(),
            "{carrier}/{shape}/{kind}"
        );
    }
    let f = Fixture::new("network.bytes", "array", "number")?;
    let n = f.native()?;
    let mut wrong = reference();
    wrong["objects"]["counter_fixture"]["attributes"]["bytes"]["type"] = json!("float_t");
    assert!(SourceOwnedRecordPlan::compile(&declaration("network.bytes"), &wrong, &n).is_err());
    let mut spec = declaration("network.bytes");
    spec["fields"][0]["encoding"] = json!("long_decimal");
    assert!(
        SourceOwnedRecordPlan::compile(&spec, &reference(), &n).is_err(),
        "text projection must not gain numeric authority"
    );
    Ok(())
}

#[test]
fn numeric_constructor_inline_replay_preserves_equivalent_exact_tokens() -> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let n = f.native()?;
    let p = SourceOwnedRecordPlan::compile(&declaration("network.bytes"), &reference(), &n)?;
    for (old, current) in [
        ("1e3", "1000"),
        ("-0.00", "0"),
        ("9007199254740993e0", "9007199254740993"),
    ] {
        let original = format!(
            r#"{{"event":{{"reference":"/event/ecspect/traffic_test/0","ecspect":{{"traffic_test":[{{"missed":{old}}}]}}}}}}"#
        );
        let c = RawDocument::parse(original.as_bytes())?;
        assert!(n.validate(&c).structure_valid());
        let source = format!(r#"{{"missed":{current}}}"#);
        let s = RawDocument::parse(source.as_bytes())?;
        let r = p.project(s.root(), &c);
        assert!(
            r.is_ok(),
            "equivalent inline integers must replay: {old}/{current}: {r:?}"
        );
        let r = r.map_err(|e| invalid(&format!("inline replay: {e:?}")))?;
        assert!(r.candidate.contains(&format!("\"missed\":{old}")));
        let changed = RawDocument::parse(br#"{"missed":9007199254740992}"#)?;
        assert!(p.project(changed.root(), &c).is_err());
    }
    Ok(())
}

#[test]
fn numeric_constructor_creates_carrier_keeps_duplicate_selection_and_enforces_pool_bound()
-> Result<(), Error> {
    let f = Fixture::new("network.bytes", "array", "number")?;
    let n = f.native()?;
    let p = SourceOwnedRecordPlan::compile(&declaration("network.bytes"), &reference(), &n)?;
    let c = RawDocument::parse(b"{}")?;
    let s = RawDocument::parse(br#"{"bytes":0}"#)?;
    let result = p
        .project(s.root(), &c)
        .map_err(|e| invalid(&format!("fresh: {e:?}")))?;
    let value: Value = serde_json::from_str(&result.candidate)?;
    assert_eq!(value["network"]["bytes"], json!([0]));
    let c=RawDocument::parse(br#"{"network":{"bytes":[0,-0.0]},"event":{"reference":"/event/ecspect/traffic_test/0","ecspect":{"traffic_test":[{"count_ref":"/network/bytes/1"}]}}}"#)?;
    let result = p
        .project(s.root(), &c)
        .map_err(|e| invalid(&format!("duplicate selected: {e:?}")))?;
    assert!(result.candidate.contains("/network/bytes/1"));
    let full = serde_json::to_vec(&json!({"network":{"bytes":vec![0;4096]}}))?;
    let full = RawDocument::parse(&full)?;
    let s = RawDocument::parse(br#"{"bytes":1,"missed":8}"#)?;
    assert!(matches!(
        p.project(s.root(), &full),
        Err(Refusal::OutputLimit)
    ));
    let full = serde_json::to_vec(&json!({"network":{"bytes":vec![0;4097]}}))?;
    let full = RawDocument::parse(&full)?;
    assert!(p.project(s.root(), &full).is_err());
    Ok(())
}

#[test]
fn numeric_constructor_preserves_decimal_text_pool_and_transaction_budget() -> Result<(), Error> {
    let f = Fixture::new("network.protocol", "array", "string")?;
    let n = f.native()?;
    let mut spec = declaration("network.protocol");
    spec["fields"][0]["encoding"] = json!("long_decimal");
    let p = SourceOwnedRecordPlan::compile(&spec, &reference(), &n)?;
    let c = RawDocument::parse(br#"{"network":{"protocol":["independent"]}}"#)?;
    let s = RawDocument::parse(br#"{"bytes":9007199254740993,"missed":0,"label":"kept"}"#)?;
    let first = p
        .project(s.root(), &c)
        .map_err(|e| invalid(&format!("text pool: {e:?}")))?;
    let result: Value = serde_json::from_str(&first.candidate)?;
    assert_eq!(
        result["network"]["protocol"],
        json!(["independent", "9007199254740993"])
    );
    let c = RawDocument::parse(first.candidate.as_bytes())?;
    assert_eq!(
        p.project(s.root(), &c)
            .map_err(|e| invalid(&format!("text replay: {e:?}")))?
            .candidate,
        first.candidate
    );
    let large = serde_json::to_vec(&json!({"bytes":1,"label":"x".repeat(600_000)}))?;
    let s = RawDocument::parse(&large)?;
    let c = RawDocument::parse(b"{}")?;
    assert!(matches!(p.project(s.root(), &c), Err(Refusal::OutputLimit)));
    Ok(())
}
