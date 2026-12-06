use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::PathBuf};
const OWNER: &str = "ecspect.target.query_info_observation";
const POINTER: &str = "/ecspect/target/query_info_observation";
fn root() -> Result<PathBuf, Error> {
    Ok(super::catalogue_root())
}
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
fn hash(v: &[u8]) -> String {
    Sha256::digest(v)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn link(kind: &str, identity: &str) -> Value {
    let owner = match (kind, identity) {
        ("target_query", _) => "entity.target",
        ("generating_rule", _) => "rule",
        ("query_span", "name") => "event",
        _ => "span",
    };
    let field = match (kind, identity) {
        ("target_query", "uid_numeric") => "raw.uid_numeric",
        (_, "name") if owner == "event" => "action",
        (_, "name") => "name",
        _ => "id",
    };
    let suffix = if owner == "event" {
        "name".to_string()
    } else {
        format!("{identity}_ref")
    };
    json!({"binding":format!("query_info_{kind}_{suffix}"),"reference":format!("{identity}_ref"),"owner":owner,"field":field})
}
fn spec(kind: &str, json_data: bool) -> Result<Value, Error> {
    let mut rules = Vec::new();
    for (operation, source, target) in [
        ("object_text", "query_string", "statement"),
        ("object_text", "data", "data_json"),
        (
            "object_paired_timestamp_millis",
            "query_time",
            "executed_at",
        ),
    ] {
        if source == "data" && !json_data {
            continue;
        }
        let route = json!({"source_identity":"selected_object","anchor":OWNER,"links":[],"owner_field":target,"identity":[{"source_field":"name","links":[link(kind,"name")]},{"source_field":"uid","links":[link(kind,"uid")]}],"uid_numeric_identity":{"encoding":if kind=="target_query"{"number"}else{"long_decimal"},"links":[link(kind,"uid_numeric")]}});
        let mut r = json!({"operation":operation,"association_id":target,"source_field":"query_info","source_descend":[],"source_object":"query_info","source_value_field":source,"target_path":format!("{OWNER}.{target}"),"target_object":"objects/extensions/query_info_observation","witnesses":[],"reference_route":route,"meaning":"Project the independently identified query into its existing native observation; preserve opaque data and exact source time without inferring a rule or span"});
        if operation == "object_text" {
            r["target_encoding"] = json!("scalar");
            r["target_validation"] = json!("supplied_context");
        }
        if source == "query_string" {
            r["target_kind"] = json!("wildcard");
        }
        if source == "data" {
            r["source_encoding"] = json!({"kind":"json_value","max_bytes":4096});
        }
        if source == "query_time" {
            r["source_datetime_field"] = json!("query_time_dt");
        }
        rules.push(r);
    }
    Ok(
        json!({"format_version":1,"id":format!("ocsf.evidence_info.query.{kind}"),"source":{"version":"1.9.0","nickel_sha256":hash(&fs::read(root()?.join("reference/ocsf/1.9.0.ncl"))?),"class":"evidence_info","class_uid":5040},"routes":[{"source_activities":[1],"target":{"kind":"state","definition":"states/live_evidence"},"context_action":"query"},{"source_activities":[0,99],"target":{"kind":"record","definition":"records/evidence_info_source_roots"}}],"rules":rules}),
    )
}
fn context(kind: &str) -> Result<Value, Error> {
    let base = root()?.join("fixtures/original-size-states/live_evidence.json");
    let mut ctx: Value = serde_json::from_slice(&fs::read(base)?)?;
    let (owner, uid, name, numeric) = match kind {
        "target_query" => (
            "/entity/target/1",
            "/entity/target/1/id",
            "/entity/target/1/name",
            "/entity/target/1/raw/uid_numeric",
        ),
        "generating_rule" => ("/rule/1", "/rule/1/id", "/rule/1/name", "/rule/1/id"),
        _ => ("/span", "/span/id", "/event/action", "/span/id"),
    };
    ctx["ecspect"]["target"]["query_info_observation"] = json!({"binding":kind,"native_ref":owner,"uid_ref":uid,"name_ref":name,"uid_numeric_ref":numeric});
    match kind {
        "target_query" => {
            ctx["entity"] = json!({"target":[{"ecspect":{"context":{"role":"query_info"}},"id":"foreign","name":"foreign"},{"ecspect":{"context":{"role":"query_info"}},"id":"9007199254740993","name":"query","raw":{"uid_numeric":9007199254740993_i64}}]})
        }
        "generating_rule" => {
            ctx["rule"] = json!([{"ecspect":{"analytic":{"context":"generating_rule"}},"id":"foreign","name":"foreign"},{"ecspect":{"analytic":{"context":"generating_rule"}},"id":"9007199254740993","name":"query"}])
        }
        _ => ctx["span"] = json!({"id":"9007199254740993"}),
    }
    Ok(ctx)
}
fn source() -> &'static [u8] {
    br#"{"class_uid":5040,"activity_id":1,"query_info":{"name":"query","uid":"9007199254740993","uid_numeric":9007199254740993,"query_string":"select 1","data":{"a.b":1e400,"nullable":null},"query_time":1000,"query_time_dt":"1970-01-01T01:00:01+01:00"}}"#
}
fn project(plan: &ConversionPlan, raw: &[u8], ctx: &Value) -> Result<Option<Value>, Error> {
    let bytes = serde_json::to_vec(ctx)?;
    let declarations: BTreeMap<_, _> = ["statement", "data_json", "executed_at"]
        .into_iter()
        .filter(|id| {
            plan.rules()
                .iter()
                .any(|r| serde_json::to_value(r).is_ok_and(|v| v["association_id"] == *id))
        })
        .map(|id| {
            (
                id.into(),
                AssociationDeclaration {
                    source_sha256: hash(raw),
                    context_sha256: hash(&bytes),
                    pairs: vec![OccurrencePair {
                        source: "/query_info".into(),
                        target: POINTER.into(),
                    }],
                },
            )
        })
        .collect();
    let result = plan.project_with_associations(raw, &bytes, &declarations)?;
    assert_eq!(result.original, raw);
    assert_eq!(result.context, bytes);
    assert!(!result.report.complete_source_conversion);
    if result.candidate.is_none() {
        println!("refusal: {:?}", result.report);
    }
    result
        .candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Error::from)
}
#[test]
fn native_query_text_and_timestamp_have_valid_publication_context() -> Result<(), Error> {
    let catalogue = Catalogue::load(&root()?)?;
    for kind in ["target_query", "generating_rule", "query_span"] {
        let plan = ConversionPlan::compile(&catalogue, nickel(&spec(kind, false)?)?.as_bytes())?;
        let out = project(&plan, source(), &context(kind)?)?
            .ok_or_else(|| Error::Invalid(format!("native baseline refused: {kind}")))?;
        assert_eq!(
            out.pointer(&format!("{POINTER}/statement")),
            Some(&json!("select 1"))
        );
        assert_eq!(
            out.pointer(&format!("{POINTER}/executed_at")),
            Some(&json!("1970-01-01T00:00:01.000Z"))
        );
    }
    Ok(())
}
#[test]
fn native_query_text_json_and_timestamp_compose_under_full_validation() -> Result<(), Error> {
    let catalogue = Catalogue::load(&root()?)?;
    for kind in ["target_query", "generating_rule", "query_span"] {
        let plan = ConversionPlan::compile(&catalogue, nickel(&spec(kind, true)?)?.as_bytes())?;
        let ctx = context(kind)?;
        let out = project(&plan, source(), &ctx)?
            .ok_or_else(|| Error::Invalid(format!("native composition refused: {kind}")))?;
        assert_eq!(
            out.pointer(&format!("{POINTER}/data_json")),
            Some(&json!(r#"{"a.b":1e400,"nullable":null}"#))
        );
        assert_eq!(
            out.pointer(&format!("{POINTER}/statement")),
            Some(&json!("select 1"))
        );
        assert_eq!(
            out.pointer(&format!("{POINTER}/executed_at")),
            Some(&json!("1970-01-01T00:00:01.000Z"))
        );
        assert_eq!(out["event"], ctx["event"]);
        assert_eq!(project(&plan, source(), &out)?, Some(out));
    }
    Ok(())
}

fn byte_spec(kind: &str) -> Result<Value, Error> {
    let mut value = spec(kind, true)?;
    let mut route = value["rules"][0]["reference_route"].clone();
    route["owner_field"] = json!("result_bytes");
    let rule = json!({"operation":"object_nonnegative_integer","association_id":"result_bytes",
        "source_field":"query_info","source_descend":[],"source_object":"query_info",
        "source_value_field":"bytes","target_path":format!("{OWNER}.result_bytes"),
        "target_object":"objects/extensions/query_info_observation","witnesses":[],
        "forbidden_target_fields":[],"reference_route":route,
        "meaning":"Reported size in bytes of query results, without deriving a size from the payload"});
    value["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("rules array missing".into()))?
        .push(rule);
    Ok(value)
}

fn byte_source(token: Option<&str>) -> Result<Vec<u8>, Error> {
    let original = std::str::from_utf8(source()).map_err(|e| Error::Invalid(e.to_string()))?;
    Ok(token
        .map_or_else(
            || original.to_string(),
            |token| {
                original.replace(
                    "\"query_info\":{",
                    &format!("\"query_info\":{{\"bytes\":{token},"),
                )
            },
        )
        .into_bytes())
}

#[test]
fn registered_query_projects_exact_values_and_refuses_conflicting_identity() -> Result<(), Error> {
    let plan = ConversionPlan::load(
        &Catalogue::load(&root()?)?,
        "ocsf.evidence_info.query_info.target_query.live_evidence",
    )?;
    let raw = byte_source(Some("9007199254740993"))?;
    let ctx = context("target_query")?;
    let out = project_bytes(&plan, &raw, &ctx)?
        .ok_or_else(|| Error::Invalid("registered query projection refused".into()))?;
    for (field, expected) in [
        ("statement", json!("select 1")),
        ("data_json", json!(r#"{"a.b":1e400,"nullable":null}"#)),
        ("executed_at", json!("1970-01-01T00:00:01.000Z")),
        ("result_bytes", json!(9_007_199_254_740_993_i64)),
    ] {
        assert_eq!(out.pointer(&format!("{POINTER}/{field}")), Some(&expected));
    }
    assert!(out.pointer(&format!("{POINTER}/query_time_dt")).is_none());
    assert_eq!(out["entity"], ctx["entity"]);
    assert_eq!(out["event"], ctx["event"]);
    assert_eq!(project_bytes(&plan, &raw, &out)?, Some(out));
    for field in ["name", "id"] {
        let mut wrong = ctx.clone();
        wrong["entity"]["target"][1][field] = json!("unrelated");
        assert!(project_bytes(&plan, &raw, &wrong)?.is_none());
    }
    assert!(project_bytes(&plan, &byte_source(Some("-1"))?, &ctx)?.is_none());
    Ok(())
}

fn project_bytes(plan: &ConversionPlan, raw: &[u8], ctx: &Value) -> Result<Option<Value>, Error> {
    let bytes = serde_json::to_vec(ctx)?;
    let declarations: BTreeMap<_, _> = ["statement", "data_json", "executed_at", "result_bytes"]
        .into_iter()
        .map(|id| {
            (
                id.into(),
                AssociationDeclaration {
                    source_sha256: hash(raw),
                    context_sha256: hash(&bytes),
                    pairs: vec![OccurrencePair {
                        source: "/query_info".into(),
                        target: POINTER.into(),
                    }],
                },
            )
        })
        .collect();
    let result = plan.project_with_associations(raw, &bytes, &declarations)?;
    assert_eq!(result.original, raw);
    assert_eq!(result.context, bytes);
    assert!(!result.report.complete_source_conversion);
    if result.candidate.is_some() {
        assert!(result.report.refusal.is_none());
        assert_eq!(result.report.object_associations.len(), 4);
        let proof = &result.report.object_associations[3].verification;
        assert!(!proof.references.is_empty());
        assert!(!proof.reference_chains.is_empty());
    }
    result
        .candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Error::from)
}

#[test]
fn result_bytes_native_composition_preserves_exact_values_absence_and_atomic_refusals()
-> Result<(), Error> {
    let catalogue = Catalogue::load(&root()?)?;
    let target = format!("{POINTER}/result_bytes");
    for kind in ["target_query", "generating_rule", "query_span"] {
        let plan = ConversionPlan::compile(&catalogue, nickel(&byte_spec(kind)?)?.as_bytes())?;
        let ctx = context(kind)?;
        for number in [0_i64, 42, 9_007_199_254_740_993, i64::MAX] {
            let raw = byte_source(Some(&number.to_string()))?;
            let out = project_bytes(&plan, &raw, &ctx)?.ok_or_else(|| {
                Error::Invalid(format!("byte projection refused: {kind}/{number}"))
            })?;
            assert_eq!(out.pointer(&target), Some(&json!(number)));
            assert_eq!(
                out.pointer(&format!("{POINTER}/statement")),
                Some(&json!("select 1"))
            );
            assert_eq!(
                out.pointer(&format!("{POINTER}/data_json")),
                Some(&json!(r#"{"a.b":1e400,"nullable":null}"#))
            );
            assert_eq!(
                out.pointer(&format!("{POINTER}/executed_at")),
                Some(&json!("1970-01-01T00:00:01.000Z"))
            );
            assert_eq!(out["event"], ctx["event"]);
            assert_eq!(project_bytes(&plan, &raw, &out)?, Some(out));
        }
        let absent = byte_source(None)?;
        let out = project_bytes(&plan, &absent, &ctx)?
            .ok_or_else(|| Error::Invalid("missing optional bytes refused".into()))?;
        assert!(out.pointer(&target).is_none());
        for token in [
            "null",
            "-1",
            "9223372036854775808",
            "1e400",
            "0.5",
            "true",
            "\"42\"",
            "[]",
            "{}",
        ] {
            assert!(
                project_bytes(&plan, &byte_source(Some(token))?, &ctx)?.is_none(),
                "{kind}/{token}"
            );
        }
        let raw = byte_source(Some("42"))?;
        let mut conflicting = ctx.clone();
        conflicting["ecspect"]["target"]["query_info_observation"]["result_bytes"] = json!(43);
        assert!(project_bytes(&plan, &raw, &conflicting)?.is_none());
        assert!(project_bytes(&plan, &absent, &conflicting)?.is_none());
        let mut wrong_identity = ctx.clone();
        wrong_identity["ecspect"]["target"]["query_info_observation"]["uid_ref"] =
            json!("/event/action");
        assert!(project_bytes(&plan, &raw, &wrong_identity)?.is_none());
        let wrong_numeric = String::from_utf8(raw.clone())
            .map_err(|e| Error::Invalid(e.to_string()))?
            .replace(
                "\"uid_numeric\":9007199254740993",
                "\"uid_numeric\":9007199254740992",
            );
        assert!(project_bytes(&plan, wrong_numeric.as_bytes(), &ctx)?.is_none());
    }
    Ok(())
}

#[test]
fn result_bytes_refuses_unsupported_route_controls_and_self_witnesses() -> Result<(), Error> {
    let catalogue = Catalogue::load(&root()?)?;
    for mutation in [
        "witness",
        "alternative",
        "not_local",
        "not_selected",
        "wrong_leaf",
        "missing_uid_identity",
    ] {
        let mut value = byte_spec("target_query")?;
        let r = &mut value["rules"][3];
        match mutation {
            "witness" => {
                r["witnesses"] = json!([{"source_depth":0,"source_field":"name","target_depth":0,"target_field":"statement"}])
            }
            "alternative" => r["forbidden_target_fields"] = json!(["statement"]),
            "not_local" => r["reference_route"]["links"] = json!([link("target_query", "name")]),
            "not_selected" => r["reference_route"]["source_identity"] = json!("parent_presence"),
            "wrong_leaf" => r["reference_route"]["owner_field"] = json!("statement"),
            _ => {
                r["reference_route"]["identity"] =
                    json!([{"source_field":"name","links":[link("target_query","name")]}])
            }
        }
        assert!(
            ConversionPlan::compile(&catalogue, nickel(&value)?.as_bytes()).is_err(),
            "{mutation}"
        );
    }
    Ok(())
}

fn action_spec() -> Result<Value, Error> {
    let mut spec = byte_spec("query_span")?;
    spec["id"] = json!("ocsf.evidence_info.query.query_action");
    for rule in spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("rules missing".into()))?
    {
        let route = rule["reference_route"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("route missing".into()))?;
        route.remove("uid_numeric_identity");
        route.insert("identity".into(), json!([{"source_field":"name","links":[{
            "binding":"query_info_query_action_name","reference":"name_ref","owner":"event","field":"action"}]}]));
        route.insert(
            "forbidden_source_fields".into(),
            json!(["uid", "uid_numeric"]),
        );
    }
    Ok(spec)
}

fn action_context() -> Result<Value, Error> {
    let mut ctx = context("query_span")?;
    ctx["ecspect"]["target"]["query_info_observation"] = json!({
        "binding":"query_action","native_ref":"/event","name_ref":"/event/action"});
    ctx.as_object_mut()
        .ok_or_else(|| Error::Invalid("context object required".into()))?
        .remove("span");
    Ok(ctx)
}

fn action_source() -> Vec<u8> {
    br#"{"class_uid":5040,"activity_id":1,"query_info":{"name":"query","query_string":"select 1","data":{"a.b":1e400,"nullable":null},"query_time":1000,"query_time_dt":"1970-01-01T01:00:01+01:00","bytes":9007199254740993}}"#.to_vec()
}

#[test]
fn query_action_projects_supported_facts_and_refuses_every_supplied_uid() -> Result<(), Error> {
    let catalogue = Catalogue::load(&root()?)?;
    let plan = ConversionPlan::compile(&catalogue, nickel(&action_spec()?)?.as_bytes())?;
    let ctx = action_context()?;
    let raw = action_source();
    let out = project_bytes(&plan, &raw, &ctx)?
        .ok_or_else(|| Error::Invalid("query_action projection refused".into()))?;
    assert_eq!(out["event"], ctx["event"]);
    assert_eq!(
        out.pointer(&format!("{POINTER}/statement")),
        Some(&json!("select 1"))
    );
    assert_eq!(
        out.pointer(&format!("{POINTER}/data_json")),
        Some(&json!(r#"{"a.b":1e400,"nullable":null}"#))
    );
    assert_eq!(
        out.pointer(&format!("{POINTER}/result_bytes")),
        Some(&json!(9_007_199_254_740_993_i64))
    );
    assert_eq!(
        out.pointer(&format!("{POINTER}/executed_at")),
        Some(&json!("1970-01-01T00:00:01.000Z"))
    );
    assert_eq!(project_bytes(&plan, &raw, &out)?, Some(out));
    let text = std::str::from_utf8(&raw).map_err(|e| Error::Invalid(e.to_string()))?;
    for field in ["uid", "uid_numeric"] {
        for literal in ["null", "42", "\"42\"", "false", "[]", "{}", "\"\""] {
            let changed = text.replace(
                "\"query_info\":{",
                &format!("\"query_info\":{{\"{field}\":{literal},"),
            );
            assert!(
                project_bytes(&plan, changed.as_bytes(), &ctx)?.is_none(),
                "{field}={literal}"
            );
            let absent = changed.replace("\"query_string\":\"select 1\",", "");
            assert!(
                project_bytes(&plan, absent.as_bytes(), &ctx)?.is_none(),
                "missing value: {field}={literal}"
            );
        }
    }
    for replacement in ["\"different\"", "\"\"", "null", "42"] {
        let changed = text.replace("\"name\":\"query\"", &format!("\"name\":{replacement}"));
        assert!(project_bytes(&plan, changed.as_bytes(), &ctx)?.is_none());
    }
    let absent = text.replace("\"name\":\"query\",", "");
    assert!(project_bytes(&plan, absent.as_bytes(), &ctx)?.is_none());
    Ok(())
}

#[test]
fn query_action_refusal_declarations_are_bounded_and_cannot_hide_identity_evidence()
-> Result<(), Error> {
    let catalogue = Catalogue::load(&root()?)?;
    for fields in [
        json!(["uid"]),
        json!(["uid_numeric"]),
        json!(["uid", "uid"]),
        json!(["name", "uid", "uid_numeric"]),
        json!(["unknown"]),
        json!(["query_string", "uid", "uid_numeric"]),
        json!(["uid.x"]),
        json!([]),
    ] {
        let mut spec = action_spec()?;
        spec["rules"][0]["reference_route"]["forbidden_source_fields"] = fields.clone();
        assert!(
            ConversionPlan::compile(&catalogue, nickel(&spec)?.as_bytes()).is_err(),
            "{fields}"
        );
    }
    Ok(())
}

fn project_optional_bytes(
    plan: &ConversionPlan,
    raw: &[u8],
    ctx: &Value,
) -> Result<Option<Value>, Error> {
    let bytes = serde_json::to_vec(ctx)?;
    let declarations = BTreeMap::from([(
        "result_bytes".into(),
        AssociationDeclaration {
            source_sha256: hash(raw),
            context_sha256: hash(&bytes),
            pairs: vec![OccurrencePair {
                source: "/query_info".into(),
                target: POINTER.into(),
            }],
        },
    )]);
    let result = plan.project_with_associations(raw, &bytes, &declarations)?;
    if result.candidate.is_none() {
        eprintln!("refusal: {}", serde_json::to_string(&result.report)?);
    }
    assert_eq!(result.original, raw);
    assert_eq!(result.context, bytes);
    assert!(!result.report.complete_source_conversion);
    result
        .candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Error::from)
}

#[test]
fn query_action_optional_value_absence_with_complete_context_refuses_uid_and_missing_required_fields()
-> Result<(), Error> {
    let catalogue = Catalogue::load(&root()?)?;
    let mut spec = action_spec()?;
    spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("rules required".into()))?
        .retain(|rule| rule["association_id"] == "result_bytes");
    let plan = ConversionPlan::compile(&catalogue, nickel(&spec)?.as_bytes())?;
    let incomplete_context = action_context()?;
    let mut ctx = incomplete_context.clone();
    ctx["ecspect"]["target"]["query_info_observation"]["statement"] = json!("select 1");
    let base = json!({"class_uid":5040,"activity_id":1,"query_info":{"name":"query","query_string":"select 1"}});
    assert_eq!(
        project_optional_bytes(&plan, &serde_json::to_vec(&base)?, &ctx)?,
        Some(ctx.clone())
    );
    assert!(
        project_optional_bytes(&plan, &serde_json::to_vec(&base)?, &incomplete_context)?.is_none()
    );
    let incomplete = br#"{"class_uid":5040,"activity_id":1,"query_info":{"name":"query"}}"#;
    assert!(project_optional_bytes(&plan, incomplete, &ctx)?.is_none());
    for field in ["uid", "uid_numeric"] {
        for value in [
            Value::Null,
            json!(42),
            json!("42"),
            json!(false),
            json!([]),
            json!({}),
            json!(""),
        ] {
            let mut source = base.clone();
            source["query_info"][field] = value.clone();
            assert!(
                project_optional_bytes(&plan, &serde_json::to_vec(&source)?, &ctx)?.is_none(),
                "{field}={value}"
            );
        }
    }
    Ok(())
}
