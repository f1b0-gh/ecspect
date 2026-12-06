include!("fixture.rs");
// Synthetic destination routes exercise conversion mechanics, not semantic OCSF credit.
use ecspect_core::conversion::{AssociationDeclaration, OccurrencePair, Rule};
use std::collections::BTreeMap;
const OWNER: &str = "ecspect.target.query_info_observation";
const TARGET: &str = "ecspect.target.query_info_observation.executed_at";

fn fixture(array: bool) -> Result<(Fixture, Value, Value), Error> {
    let f = Fixture::new()?;
    let maintained = super::catalogue_root();
    fs::copy(
        maintained.join("catalogue/objects/extensions/query_info_observation/main.ncl"),
        f.0.join("catalogue/object.ncl"),
    )?;
    let schema = json!({"format_version":1,"fields":{OWNER:{"cardinality":if array {"array"} else {"scalar"},"fields":{
        "name_ref":{"cardinality":"scalar","required":true},"executed_at":{"cardinality":"scalar"}
    }}}});
    set_schema(&f, &schema)?;
    let mut spec = f.spec()?;
    let (root, object, epoch) = if array {
        ("enrichments", "enrichment", "created_time")
    } else {
        ("query_info", "query_info", "query_time")
    };
    if !array {
        spec["source"]["class"] = json!("process_query");
        spec["source"]["class_uid"] = json!(5015);
        spec["routes"] = json!([
            {"source_activities":[1],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":["profiles/flags"]}},
            {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}
        ]);
    }
    spec["rules"] = json!([{"operation":"object_paired_timestamp_millis","association_id":"instant",
        "source_field":root,"source_descend":[],"source_object":object,"source_value_field":epoch,
        "source_datetime_field":format!("{epoch}_dt"),"target_path":TARGET,"target_object":"objects/flags",
        "witnesses":[{"source_depth":0,"source_field":"name","target_depth":0,"target_field":"name_ref"}],
        "meaning":"Exact source-owner instant; synthetic route for isolated mechanics qualification"}]);
    Ok((f, spec, schema))
}
fn set_schema(f: &Fixture, schema: &Value) -> Result<(), Error> {
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(
            &json!({"name":"flags","classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},"schema":schema}),
        )?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({"record":"unclassified","schema":schema}))?,
    )?;
    Ok(())
}
fn context(array: bool) -> Value {
    let owners = if array {
        json!([{"name_ref":"second"},{"name_ref":"first"}])
    } else {
        json!({"name_ref":"first"})
    };
    json!({"ecspect":{"class":"authentication","activity":"logon","target":{"query_info_observation":owners}},"user":{"name":"fixture"},"service":{"name":"fixture"}})
}
fn association(raw: &[u8], ctx: &[u8], array: bool) -> BTreeMap<String, AssociationDeclaration> {
    let hash = |v: &[u8]| {
        Sha256::digest(v)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let pairs = if array {
        vec![
            OccurrencePair {
                source: "/enrichments/0".into(),
                target: "/ecspect/target/query_info_observation/1".into(),
            },
            OccurrencePair {
                source: "/enrichments/1".into(),
                target: "/ecspect/target/query_info_observation/0".into(),
            },
        ]
    } else {
        vec![OccurrencePair {
            source: "/query_info".into(),
            target: "/ecspect/target/query_info_observation".into(),
        }]
    };
    BTreeMap::from([(
        "instant".into(),
        AssociationDeclaration {
            source_sha256: hash(raw),
            context_sha256: hash(ctx),
            pairs,
        },
    )])
}
fn source(epoch: Option<Value>, text: Option<Value>) -> Value {
    let mut v = json!({"class_uid":5015,"activity_id":1,"query_info":{"name":"first","query_string":"select 1"}});
    if let Some(e) = epoch {
        v["query_info"]["query_time"] = e;
    }
    if let Some(t) = text {
        v["query_info"]["query_time_dt"] = t;
    }
    v
}
#[test]
fn nested_timestamp_contract_is_explicit_and_source_bound() -> Result<(), Error> {
    let (_, spec, _) = fixture(false)?;
    let rule: Rule = serde_json::from_value(spec["rules"][0].clone())?;
    assert_eq!(rule.targets().collect::<Vec<_>>(), vec![(TARGET, "date")]);
    Ok(())
}
#[test]
fn nested_query_instants_normalize_epoch_datetime_and_agreeing_pairs() -> Result<(), Error> {
    let (f, spec, _) = fixture(false)?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(false))?;
    for (epoch, text, want) in [
        (Some(json!(0)), None, "1970-01-01T00:00:00.000Z"),
        (Some(json!(-1)), None, "1969-12-31T23:59:59.999Z"),
        (
            None,
            Some(json!("1970-01-01T01:00:00+01:00")),
            "1970-01-01T00:00:00.000Z",
        ),
        (
            Some(json!(1)),
            Some(json!("1970-01-01T00:00:00.001Z")),
            "1970-01-01T00:00:00.001Z",
        ),
    ] {
        let raw = serde_json::to_vec(&source(epoch, text))?;
        let result = plan.project_with_associations(&raw, &ctx, &association(&raw, &ctx, false))?;
        let output = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
        assert_eq!(
            serde_json::from_str::<Value>(output)?
                .pointer("/ecspect/target/query_info_observation/executed_at"),
            Some(&json!(want))
        );
        assert_eq!(result.original, raw);
        assert_eq!(result.context, ctx);
        assert_eq!(result.report.object_occurrences.len(), 2);
        assert!(
            result
                .report
                .object_occurrences
                .iter()
                .any(|o| o.source_pointer.ends_with("/query_time_dt"))
        );
    }
    Ok(())
}
#[test]
fn nested_instants_refuse_disagreement_precision_null_and_missing_owner_facts() -> Result<(), Error>
{
    let (f, spec, _) = fixture(false)?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(false))?;
    for (epoch, text) in [
        (Some(json!(1)), Some(json!("1970-01-01T00:00:00Z"))),
        (Some(json!(null)), None),
        (Some(json!(0.5)), None),
        (Some(json!("0")), None),
        (None, Some(json!(null))),
        (None, Some(json!("1970-01-01T00:00:00.0001Z"))),
        (None, Some(json!("1970-01-01T00:00:00-00:00"))),
        (None, Some(json!("1970-01-01T00:00:60Z"))),
        (Some(json!(253402300800000_i64)), None),
    ] {
        let raw = serde_json::to_vec(&source(epoch, text))?;
        let r = plan.project_with_associations(&raw, &ctx, &association(&raw, &ctx, false))?;
        assert!(r.candidate.is_none(), "{:?}", r.report);
        assert!(r.report.candidate_sha256.is_none());
    }
    let mut raw = source(Some(json!(0)), None);
    raw["query_info"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .remove("query_string");
    let raw = serde_json::to_vec(&raw)?;
    assert!(
        plan.project_with_associations(&raw, &ctx, &association(&raw, &ctx, false))?
            .candidate
            .is_none()
    );
    Ok(())
}
#[test]
fn nested_instants_preserve_equivalent_target_and_optional_absence() -> Result<(), Error> {
    let (f, spec, _) = fixture(false)?;
    let plan = f.compile(&spec)?;
    for current in [json!(0), json!("1970-01-01T01:00:00+01:00")] {
        let raw = serde_json::to_vec(&source(Some(json!(0)), None))?;
        let mut ctx = context(false);
        ctx["ecspect"]["target"]["query_info_observation"]["executed_at"] = current.clone();
        let ctx = serde_json::to_vec(&ctx)?;
        let r = plan.project_with_associations(&raw, &ctx, &association(&raw, &ctx, false))?;
        let output = r
            .candidate
            .ok_or_else(|| Error::Invalid(format!("{:?}", r.report)))?;
        assert_eq!(
            serde_json::from_str::<Value>(&output)?
                .pointer("/ecspect/target/query_info_observation/executed_at"),
            Some(&current)
        );
    }
    let raw = serde_json::to_vec(&source(None, None))?;
    let ctx = serde_json::to_vec(&context(false))?;
    assert!(
        plan.project_with_associations(&raw, &ctx, &association(&raw, &ctx, false))?
            .candidate
            .is_some()
    );
    Ok(())
}
#[test]
fn array_instants_keep_reordered_owners_separate_and_refuse_late_conflict() -> Result<(), Error> {
    let (f, spec, _) = fixture(true)?;
    let plan = f.compile(&spec)?;
    let value = json!({"class_uid":3002,"activity_id":1,"enrichments":[
        {"name":"first","value":"one","data":null,"created_time":0},
        {"name":"second","value":"two","data":{},"created_time_dt":"1970-01-01T00:00:01Z"}]});
    let raw = serde_json::to_vec(&value)?;
    let ctx = serde_json::to_vec(&context(true))?;
    let r = plan.project_with_associations(&raw, &ctx, &association(&raw, &ctx, true))?;
    let output = r
        .candidate
        .ok_or_else(|| Error::Invalid(format!("{:?}", r.report)))?;
    let output: Value = serde_json::from_str(&output)?;
    assert_eq!(
        output.pointer("/ecspect/target/query_info_observation/1/executed_at"),
        Some(&json!("1970-01-01T00:00:00.000Z"))
    );
    assert_eq!(
        output.pointer("/ecspect/target/query_info_observation/0/executed_at"),
        Some(&json!("1970-01-01T00:00:01.000Z"))
    );
    let mut conflict = context(true);
    conflict["ecspect"]["target"]["query_info_observation"][0]["executed_at"] = json!(0);
    let conflict = serde_json::to_vec(&conflict)?;
    let r = plan.project_with_associations(&raw, &conflict, &association(&raw, &conflict, true))?;
    assert!(r.candidate.is_none());
    assert!(r.report.candidate_sha256.is_none());
    assert!(
        plan.project_with_associations(&raw, &conflict, &association(&raw, &ctx, true))?
            .candidate
            .is_none()
    );
    let mut missing = value;
    missing["enrichments"][1]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .remove("data");
    let missing = serde_json::to_vec(&missing)?;
    assert!(
        plan.project_with_associations(&missing, &ctx, &association(&missing, &ctx, true))?
            .candidate
            .is_none()
    );
    Ok(())
}
#[test]
fn timestamp_preparation_refuses_wrong_pair_witness_owner_and_shape() -> Result<(), Error> {
    let (f, spec, schema) = fixture(false)?;
    let _ = f.compile(&spec)?;
    for (field, value) in [
        ("source_datetime_field", json!("name")),
        ("source_object", json!("process")),
        (
            "target_path",
            json!("ecspect.target.query_info_observation.name_ref"),
        ),
    ] {
        let mut bad = spec.clone();
        bad["rules"][0][field] = value;
        assert!(f.compile(&bad).is_err());
    }
    let mut bad = spec.clone();
    bad["rules"][0]["witnesses"][0]["source_field"] = json!("query_time_dt");
    assert!(f.compile(&bad).is_err());
    let mut bad = schema.clone();
    bad["fields"][OWNER]["fields"]["executed_at"]["cardinality"] = json!("array");
    set_schema(&f, &bad)?;
    assert!(f.compile(&spec).is_err());
    Ok(())
}

#[test]
fn optional_owner_absence_is_explicit_and_target_without_source_is_refused() -> Result<(), Error> {
    let (f, spec, _) = fixture(false)?;
    let plan = f.compile(&spec)?;
    let raw = serde_json::to_vec(&json!({"class_uid":5015,"activity_id":1}))?;
    let mut ctx = context(false);
    ctx["ecspect"]["target"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .remove("query_info_observation");
    let ctx = serde_json::to_vec(&ctx)?;
    let mut pairs = association(&raw, &ctx, false);
    pairs
        .get_mut("instant")
        .ok_or_else(|| Error::Invalid("association".into()))?
        .pairs
        .clear();
    assert!(
        plan.project_with_associations(&raw, &ctx, &pairs)?
            .candidate
            .is_some()
    );
    let raw = serde_json::to_vec(&source(None, None))?;
    let mut ctx = context(false);
    ctx["ecspect"]["target"]["query_info_observation"]["executed_at"] = json!(0);
    let ctx = serde_json::to_vec(&ctx)?;
    let result = plan.project_with_associations(&raw, &ctx, &association(&raw, &ctx, false))?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        json!("target_without_source")
    );
    Ok(())
}

#[test]
fn array_owner_pairing_requires_independent_identity_even_with_fresh_hashes() -> Result<(), Error> {
    let (f, spec, _) = fixture(true)?;
    let plan = f.compile(&spec)?;
    let raw = serde_json::to_vec(&json!({"class_uid":3002,"activity_id":1,"enrichments":[
        {"name":"first","value":"one","data":[null,{"a.b":42}],"created_time":0},
        {"name":"second","value":"two","data":null,"created_time":1}]}))?;
    let ctx = serde_json::to_vec(&context(true))?;
    let mut pairs = association(&raw, &ctx, true);
    assert!(
        plan.project_with_associations(&raw, &ctx, &pairs)?
            .candidate
            .is_some()
    );
    let declaration = pairs
        .get_mut("instant")
        .ok_or_else(|| Error::Invalid("association".into()))?;
    declaration.pairs[0].target = "/ecspect/target/query_info_observation/0".into();
    declaration.pairs[1].target = "/ecspect/target/query_info_observation/1".into();
    let result = plan.project_with_associations(&raw, &ctx, &pairs)?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        json!("association")
    );
    Ok(())
}

#[test]
fn timestamp_requires_unconditional_scalar_leaf_instead_of_permissive_or_conditional_shape()
-> Result<(), Error> {
    use ecspect_core::validation::{Selection, ValidationPlan};
    let (f, spec, schema) = fixture(false)?;
    let _ = f.compile(&spec)?;
    let selection: Selection = serde_json::from_value(spec["routes"][0]["target"].clone())?;
    let mut permissive = schema.clone();
    permissive["fields"][OWNER]["fields"]["executed_at"]["cardinality"] = json!("native");
    let mut conditional = permissive.clone();
    conditional["if_present"] = json!({format!("{OWNER}.name_ref"): {"fields": {
        OWNER: {"cardinality":"scalar", "fields":{"executed_at":{"cardinality":"scalar"}}}
    }}});
    for shape in [permissive, conditional] {
        set_schema(&f, &shape)?;
        // Establish that the schema itself is valid; the projection must refuse
        // a date whose scalar shape is not proved unconditionally.
        let _ = ValidationPlan::compile(&Catalogue::load(&f.0)?, &selection)?;
        match f.compile(&spec) {
            Err(Error::Invalid(message)) => {
                assert!(message.contains("unconditional scalar date"), "{message}")
            }
            Err(error) => return Err(error),
            Ok(_) => return Err(Error::Invalid("unproved date scalar admitted".into())),
        }
    }
    Ok(())
}
