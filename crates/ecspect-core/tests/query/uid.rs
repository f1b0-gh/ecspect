include!("fixture.rs");
// Association mechanics only: these synthetic routes confer no OCSF mapping credit.
use ecspect_core::conversion::{AssociationDeclaration, OccurrencePair};
use std::collections::BTreeMap;
const OWNER: &str = "ecspect.target.query_info_observation";
const POINTER: &str = "/ecspect/target/query_info_observation";

fn fixture(kind: &str) -> Result<(Fixture, Value, Value), Error> {
    let f = Fixture::new()?;
    let maintained = super::catalogue_root();
    fs::copy(
        maintained.join("catalogue/objects/extensions/query_info_observation/main.ncl"),
        f.0.join("catalogue/object.ncl"),
    )?;
    let mut schema = json!({"format_version":1,"fields":{
        "service":{"cardinality":"array","fields":{"id":{"cardinality":"scalar"},"name":{"cardinality":"scalar"}}},
        OWNER:{"cardinality":"scalar","fields":{
            "native_ref":{"cardinality":"scalar","required":true},"name_ref":{"cardinality":"scalar"},"uid_ref":{"cardinality":"scalar"},
            "statement":{"cardinality":"scalar"},"data_json":{"cardinality":"scalar"},"executed_at":{"cardinality":"scalar"}}}
    },"record_references":{
        "native":{"source":{"root":OWNER,"descend":[{"field":"native_ref"}]},"target":"service"},
        "name":{"source":{"root":OWNER,"descend":[{"field":"name_ref"}]},"target":{"root":"service","descend":[{"field":"name"}],"value_type":"string"},"within":{"kind":"source_ancestor_reference","depth":0,"field":"native_ref","target_field":"name"}},
        "uid":{"source":{"root":OWNER,"descend":[{"field":"uid_ref"}]},"target":{"root":"service","descend":[{"field":"id"}],"value_type":"string"},"within":{"kind":"source_ancestor_reference","depth":0,"field":"native_ref","target_field":"id"}}
    },"record_json_text":{"data":{"source":{"root":OWNER,"descend":[{"field":"data_json"}]},"mode":"value_exact"}}});
    if kind == "text"
        && let Some(fields) = schema.as_object_mut()
    {
        fields.remove("record_json_text");
    }
    // Replace the fixture event's scalar service.name constraint with its object route.
    for file in ["auth.ncl", "session.ncl", "raw.ncl"] {
        let path = f.0.join("catalogue").join(file);
        let mut value = ecspect_core::evaluate(&path, None)?;
        value["schema"] = schema.clone();
        fs::write(path, nickel(&value)?)?;
    }
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(
            &json!({"name":"flags","classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},"schema":schema}),
        )?,
    )?;
    let mut spec = f.spec()?;
    spec["source"]["class"] = json!("process_query");
    spec["source"]["class_uid"] = json!(5015);
    spec["routes"] = json!([
        {"source_activities":[1],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":["profiles/flags"]}},
        {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}
    ]);
    let field = match kind {
        "json" => "data_json",
        "timestamp" => "executed_at",
        _ => "statement",
    };
    let source = match kind {
        "json" => "data",
        "timestamp" => "query_time",
        _ => "query_string",
    };
    let mut rule = json!({"operation":"object_text","association_id":"value","source_field":"query_info","source_descend":[],"source_object":"query_info","source_value_field":source,"target_path":format!("{OWNER}.{field}"),"target_object":"objects/flags","target_encoding":"scalar","target_validation":"supplied_context","witnesses":[],
        "reference_route":{"source_identity":"selected_object","anchor":OWNER,"links":[],"owner_field":field,"identity":[
            {"source_field":"name","links":[{"binding":"name","reference":"name_ref","owner":"service","field":"name"}]},
            {"source_field":"uid","links":[{"binding":"uid","reference":"uid_ref","owner":"service","field":"id"}]}
        ]},"meaning":"Independent native identity proves the supplied observation owner; synthetic source route only"});
    if kind == "text" {
        rule["target_kind"] = json!("wildcard");
    }
    if kind == "json" {
        rule["source_encoding"] = json!({"kind":"json_value","max_bytes":4096});
    }
    if kind == "timestamp" {
        rule["operation"] = json!("object_paired_timestamp_millis");
        rule["source_datetime_field"] = json!("query_time_dt");
        if let Some(map) = rule.as_object_mut() {
            map.remove("target_encoding");
            map.remove("target_validation");
        }
    }
    spec["rules"] = json!([rule]);
    // Return the admitted source schema for negative authority tests.
    schema["format_version"] = json!(1);
    Ok((f, spec, schema))
}
fn documents() -> (Value, Value) {
    (
        json!({"class_uid":5015,"activity_id":1,"query_info":{"uid":"q1","name":"query","query_string":"select 1"}}),
        json!({"ecspect":{"class":"authentication","activity":"logon","target":{"query_info_observation":{"native_ref":"/service/1","uid_ref":"/service/1/id","name_ref":"/service/1/name"}}},"service":[{"id":"q1","name":"query"},{"id":"q1","name":"query"}]}),
    )
}
fn project(plan: &ConversionPlan, raw: &[u8], ctx: &Value) -> Result<Option<Value>, Error> {
    let context = serde_json::to_vec(ctx)?;
    let hash = |v: &[u8]| {
        Sha256::digest(v)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let source = ecspect_core::raw_document::RawDocument::parse(raw)?;
    let declarations = BTreeMap::from([(
        "value".into(),
        AssociationDeclaration {
            source_sha256: hash(raw),
            context_sha256: hash(&context),
            pairs: if source.root().get("query_info").is_some() {
                vec![OccurrencePair {
                    source: "/query_info".into(),
                    target: POINTER.into(),
                }]
            } else {
                vec![]
            },
        },
    )]);
    let result = plan.project_with_associations(raw, &context, &declarations)?;
    assert_eq!(result.original, raw);
    assert_eq!(result.context, context);
    assert!(!result.report.complete_source_conversion);
    result
        .candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Error::from)
}
#[test]
fn anchor_local_text_uses_referenced_identity_and_preserves_original_owner() -> Result<(), Error> {
    let (f, spec, _) = fixture("text")?;
    let plan = f.compile(&spec)?;
    let (raw, ctx) = documents();
    let actual = project(&plan, &serde_json::to_vec(&raw)?, &ctx)?
        .ok_or_else(|| Error::Invalid("projection refused".into()))?;
    assert_eq!(
        actual.pointer(&format!("{POINTER}/statement")),
        Some(&json!("select 1"))
    );
    assert_eq!(actual["service"], ctx["service"]);
    Ok(())
}
#[test]
fn anchor_local_json_preserves_exact_numbers_null_and_opaque_keys() -> Result<(), Error> {
    let (f, spec, _) = fixture("json")?;
    let plan = f.compile(&spec)?;
    let (_, ctx) = documents();
    for value in [
        "null",
        "1e400",
        "9007199254740993",
        r#"[null,{"a.b":42}]"#,
        r#""hello""#,
        "true",
    ] {
        let raw = format!(
            r#"{{"class_uid":5015,"activity_id":1,"query_info":{{"name":"query","query_string":"select 1","data":{value}}}}}"#
        );
        let out = project(&plan, raw.as_bytes(), &ctx)?
            .ok_or_else(|| Error::Invalid("JSON projection refused".into()))?;
        assert_eq!(
            out.pointer(&format!("{POINTER}/data_json")),
            Some(&json!(value))
        );
        assert_eq!(project(&plan, raw.as_bytes(), &out)?, Some(out));
    }
    Ok(())
}
#[test]
fn anchor_local_timestamp_accepts_epoch_and_datetime_alias() -> Result<(), Error> {
    let (f, spec, _) = fixture("timestamp")?;
    let plan = f.compile(&spec)?;
    let (mut raw, ctx) = documents();
    for pair in [
        json!({"query_time":1000}),
        json!({"query_time_dt":"1970-01-01T00:00:01Z"}),
        json!({"query_time":1000,"query_time_dt":"1970-01-01T01:00:01+01:00"}),
    ] {
        raw["query_info"] = json!({"uid":"q1","query_string":"select 1"});
        if let (Some(target), Some(fields)) = (raw["query_info"].as_object_mut(), pair.as_object())
        {
            target.extend(fields.clone());
        }
        let out = project(&plan, &serde_json::to_vec(&raw)?, &ctx)?
            .ok_or_else(|| Error::Invalid("timestamp projection refused".into()))?;
        assert_eq!(
            out.pointer(&format!("{POINTER}/executed_at")),
            Some(&json!("1970-01-01T00:00:01.000Z"))
        );
    }
    Ok(())
}
#[test]
fn anchor_local_identity_is_exhaustive_independent_and_owner_bound() -> Result<(), Error> {
    for kind in ["json", "timestamp"] {
        let (f, spec, _) = fixture(kind)?;
        let plan = f.compile(&spec)?;
        let (mut raw, ctx) = documents();
        raw["query_info"]["data"] = json!(null);
        raw["query_info"]["query_time"] = json!(1000);
        for mode in 0..5 {
            let mut bad = raw.clone();
            let mut target = ctx.clone();
            match mode {
                0 => bad["query_info"]["uid"] = json!("wrong"),
                1 => {
                    if let Some(v) = bad["query_info"].as_object_mut() {
                        v.remove("uid");
                        v.remove("name");
                    }
                }
                2 => {
                    target["ecspect"]["target"]["query_info_observation"]["uid_ref"] =
                        json!("/service/0/id")
                }
                3 => {
                    bad["query_info"]
                        .as_object_mut()
                        .map(|v| v.remove("query_string"));
                }
                _ => bad["query_info"]["name"] = json!("   "),
            }
            assert!(
                project(&plan, &serde_json::to_vec(&bad)?, &target)?.is_none(),
                "{kind}/{mode}"
            );
        }
        let mut incomplete = spec.clone();
        incomplete["rules"][0]["reference_route"]["identity"]
            .as_array_mut()
            .map(|v| v.pop());
        assert!(f.compile(&incomplete).is_err());
    }
    Ok(())
}
#[test]
fn anchor_local_missing_source_and_value_conflicts_refuse_atomically() -> Result<(), Error> {
    for kind in ["json", "timestamp"] {
        let (f, spec, _) = fixture(kind)?;
        let plan = f.compile(&spec)?;
        let (mut raw, mut ctx) = documents();
        let (source, target, value, wrong) = if kind == "json" {
            ("data", "data_json", json!([1, 2]), json!("[2,1]"))
        } else {
            (
                "query_time",
                "executed_at",
                json!(1000),
                json!("1970-01-01T00:00:02Z"),
            )
        };
        raw["query_info"][source] = value;
        ctx["ecspect"]["target"]["query_info_observation"][target] = wrong;
        assert!(project(&plan, &serde_json::to_vec(&raw)?, &ctx)?.is_none());
        raw.as_object_mut().map(|m| m.remove("query_info"));
        assert!(project(&plan, &serde_json::to_vec(&raw)?, &ctx)?.is_none());
        ctx["ecspect"]["target"]
            .as_object_mut()
            .map(|m| m.remove("query_info_observation"));
        assert!(project(&plan, &serde_json::to_vec(&raw)?, &ctx)?.is_some());
    }
    Ok(())
}

#[test]
fn anchor_local_admission_requires_real_authority_and_exact_domains() -> Result<(), Error> {
    for kind in ["json", "timestamp"] {
        let (f, spec, schema) = fixture(kind)?;
        f.compile(&spec)?;
        for mode in 0..4 {
            let mut bad = spec.clone();
            match mode {
                0 => bad["rules"][0]["reference_route"]["identity"] = json!([]),
                1 => {
                    bad["rules"][0]["reference_route"]["identity"][0]["links"][0]["binding"] =
                        json!("missing")
                }
                2 => bad["rules"][0]["reference_route"]["owner_field"] = json!("native_ref"),
                _ => {
                    bad["rules"][0]["reference_route"]["source_identity"] = json!("parent_presence")
                }
            }
            assert!(f.compile(&bad).is_err(), "{kind}/{mode}");
        }
        let mut weak = schema;
        if kind == "json" {
            weak["record_json_text"]["data"]["mode"] = json!("object_exact");
        } else {
            weak["fields"][OWNER]["fields"]["executed_at"]["cardinality"] = json!("array");
        }
        for file in ["auth.ncl", "session.ncl", "raw.ncl", "flags.ncl"] {
            let path = f.0.join("catalogue").join(file);
            let mut doc = ecspect_core::evaluate(&path, None)?;
            doc["schema"] = weak.clone();
            fs::write(path, nickel(&doc)?)?;
        }
        assert!(f.compile(&spec).is_err(), "{kind} weak domain");
    }
    Ok(())
}

fn numeric_fixture(kind: &str, encoding: &str) -> Result<(Fixture, Value), Error> {
    let (f, mut spec, schema) = fixture(kind)?;
    let replace = |value: &Value| -> Result<Value, Error> {
        Ok(serde_json::from_str(
            &serde_json::to_string(value)?
                .replace("\"service\"", "\"process\"")
                .replace(":\"id\"", ":\"entity_id\""),
        )?)
    };
    let mut schema = replace(&schema)?;
    let id = schema["fields"]["process"]["fields"]
        .as_object_mut()
        .and_then(|v| v.remove("id"))
        .ok_or_else(|| Error::Invalid("fixture ID field missing".into()))?;
    schema["fields"]["process"]["fields"]["entity_id"] = id;
    spec = replace(&spec)?;
    schema["fields"]["process"]["fields"]["pid"] = json!({"cardinality":"scalar"});
    schema["fields"][OWNER]["fields"]["uid_numeric_ref"] = json!({"cardinality":"scalar"});
    let field = if encoding == "number" {
        "pid"
    } else {
        "entity_id"
    };
    schema["record_references"]["numeric"] = json!({
        "source":{"root":OWNER,"descend":[{"field":"uid_numeric_ref"}]},
        "target":{"root":"process","descend":[{"field":field}],"value_type":if encoding=="number" {"number"} else {"string"}},
        "within":{"kind":"source_ancestor_reference","depth":0,"field":"native_ref","target_field":field}
    });
    for file in ["auth.ncl", "session.ncl", "raw.ncl", "flags.ncl"] {
        let path = f.0.join("catalogue").join(file);
        let mut value = ecspect_core::evaluate(&path, None)?;
        value["schema"] = schema.clone();
        fs::write(path, nickel(&value)?)?;
    }
    spec["rules"][0]["reference_route"]["uid_numeric_identity"] = json!({"encoding":encoding,"links":[{
        "binding":"numeric","reference":"uid_numeric_ref","owner":"process","field":field
    }]});
    Ok((f, spec))
}
fn numeric_documents(encoding: &str) -> (Value, Value) {
    let uid = if encoding == "number" {
        "q1"
    } else {
        "9007199254740993"
    };
    let raw = json!({"class_uid":5015,"activity_id":1,"query_info":{"uid":uid,"uid_numeric":9007199254740993_i64,"name":"query","query_string":"select 1","data":{"ok":true},"query_time":1000}});
    let field = if encoding == "number" {
        "pid"
    } else {
        "entity_id"
    };
    let ctx = json!({"ecspect":{"class":"authentication","activity":"logon","target":{"query_info_observation":{
        "native_ref":"/process/1","uid_ref":"/process/1/entity_id","name_ref":"/process/1/name","uid_numeric_ref":format!("/process/1/{field}")
    }}},"process":[{"entity_id":uid,"name":"query","pid":9007199254740993_i64},{"entity_id":uid,"name":"query","pid":9007199254740993_i64}]});
    (raw, ctx)
}

#[test]
fn source_numeric_uid_agrees_before_text_json_and_time_projection() -> Result<(), Error> {
    for encoding in ["number", "long_decimal"] {
        for kind in ["text", "json", "timestamp"] {
            let (f, spec) = numeric_fixture(kind, encoding)?;
            let plan = f.compile(&spec)?;
            let (raw, ctx) = numeric_documents(encoding);
            let out = project(&plan, &serde_json::to_vec(&raw)?, &ctx)?
                .ok_or_else(|| Error::Invalid("numeric agreement refused".into()))?;
            assert_eq!(out["process"], ctx["process"]);
            assert_eq!(project(&plan, &serde_json::to_vec(&raw)?, &out)?, Some(out));
        }
    }
    Ok(())
}

#[test]
fn numeric_uid_mismatch_missing_companion_and_foreign_owner_refuse_atomically() -> Result<(), Error>
{
    for encoding in ["number", "long_decimal"] {
        let (f, spec) = numeric_fixture("json", encoding)?;
        let plan = f.compile(&spec)?;
        let (raw, ctx) = numeric_documents(encoding);
        for mode in 0..8 {
            let mut input = raw.clone();
            let mut target = ctx.clone();
            match mode {
                0 => input["query_info"]["uid_numeric"] = json!(9007199254740992_i64),
                1 => {
                    input["query_info"].as_object_mut().map(|v| v.remove("uid"));
                }
                2 => input["query_info"]["uid_numeric"] = json!(null),
                3 => input["query_info"]["uid_numeric"] = json!("9007199254740993"),
                4 => input["query_info"]["uid_numeric"] = json!(9223372036854775808_u64),
                5 => input["query_info"]["uid_numeric"] = json!(1.5),
                6 => {
                    target["ecspect"]["target"]["query_info_observation"]["uid_numeric_ref"] =
                        json!(if encoding == "number" {
                            "/process/0/pid"
                        } else {
                            "/process/0/entity_id"
                        });
                }
                _ => {
                    target["ecspect"]["target"]["query_info_observation"]
                        .as_object_mut()
                        .map(|v| v.remove("uid_numeric_ref"));
                }
            }
            assert!(
                project(&plan, &serde_json::to_vec(&input)?, &target)?.is_none(),
                "{encoding}/{mode}"
            );
        }
    }
    Ok(())
}

#[test]
fn optional_numeric_uid_stays_optional_but_requires_independent_uid_declaration()
-> Result<(), Error> {
    let (f, mut spec) = numeric_fixture("text", "number")?;
    let plan = f.compile(&spec)?;
    let (mut raw, mut ctx) = numeric_documents("number");
    raw["query_info"]
        .as_object_mut()
        .map(|v| v.remove("uid_numeric"));
    ctx["ecspect"]["target"]["query_info_observation"]
        .as_object_mut()
        .map(|v| v.remove("uid_numeric_ref"));
    assert!(project(&plan, &serde_json::to_vec(&raw)?, &ctx)?.is_some());
    spec["rules"][0]["reference_route"]["identity"] = json!([{ "source_field":"name","links":[{"binding":"name","reference":"name_ref","owner":"process","field":"name"}]}]);
    assert!(f.compile(&spec).is_err());
    Ok(())
}

#[test]
fn declared_numeric_encoding_must_match_the_native_reference_authority() -> Result<(), Error> {
    for encoding in ["number", "long_decimal"] {
        let (f, mut spec) = numeric_fixture("text", encoding)?;
        f.compile(&spec)?;
        spec["rules"][0]["reference_route"]["uid_numeric_identity"]["encoding"] =
            json!(if encoding == "number" {
                "long_decimal"
            } else {
                "number"
            });
        assert!(f.compile(&spec).is_err());
    }
    Ok(())
}

mod edges {
    use super::*;

    #[test]
    fn numeric_agreement_preserves_long_bounds_and_requires_canonical_decimal() -> Result<(), Error>
    {
        for encoding in ["number", "long_decimal"] {
            let (f, spec) = numeric_fixture("text", encoding)?;
            let plan = f.compile(&spec)?;
            for value in [i64::MIN, 0, i64::MAX] {
                let (mut raw, mut ctx) = numeric_documents(encoding);
                raw["query_info"]["uid_numeric"] = json!(value);
                ctx["process"][1]["pid"] = json!(value);
                if encoding == "long_decimal" {
                    raw["query_info"]["uid"] = json!(value.to_string());
                    ctx["process"][1]["entity_id"] = json!(value.to_string());
                }
                assert!(
                    project(&plan, &serde_json::to_vec(&raw)?, &ctx)?.is_some(),
                    "{encoding}/{value}"
                );
            }
        }
        let (f, spec) = numeric_fixture("text", "long_decimal")?;
        let plan = f.compile(&spec)?;
        for token in ["+1", "01", "1e0", " 1", "1 ", "-0"] {
            let (mut raw, mut ctx) = numeric_documents("long_decimal");
            raw["query_info"]["uid_numeric"] = json!(if token == "-0" { 0 } else { 1 });
            raw["query_info"]["uid"] = json!(token);
            ctx["process"][1]["entity_id"] = json!(token);
            assert!(
                project(&plan, &serde_json::to_vec(&raw)?, &ctx)?.is_none(),
                "{token}"
            );
        }
        Ok(())
    }

    #[test]
    fn numeric_reference_cannot_be_produced_by_the_projection_it_justifies() -> Result<(), Error> {
        let (f, mut spec) = numeric_fixture("text", "number")?;
        spec["rules"][0]["target_path"] = json!(format!("{OWNER}.uid_numeric_ref"));
        spec["rules"][0]["target_kind"] = json!("keyword");
        spec["rules"][0]["reference_route"]["owner_field"] = json!("uid_numeric_ref");
        let mut baseline = spec.clone();
        baseline["rules"][0]["reference_route"]
            .as_object_mut()
            .map(|v| v.remove("uid_numeric_identity"));
        f.compile(&baseline)?;
        assert!(f.compile(&spec).is_err());
        Ok(())
    }
}
