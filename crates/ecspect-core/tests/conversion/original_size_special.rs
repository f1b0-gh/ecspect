//! Independent subject contexts for source classes without an earlier Event target.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{env, fs};

fn refuse(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    reason: &str,
) -> Result<(), Error> {
    let source_bytes = serde_json::to_vec(source)?;
    let context_bytes = serde_json::to_vec(context)?;
    let result = plan.project(&source_bytes, &context_bytes)?;
    assert!(result.candidate.is_none());
    assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
    assert_eq!(result.original, source_bytes);
    assert_eq!(result.context, context_bytes);
    Ok(())
}

#[test]
#[ignore = "maintained special class size campaign with independent native contexts"]
fn maintained_special_original_size_routes_and_contexts() -> Result<(), Error> {
    let root = super::maintained_size_root()?;
    let source_class = env::var("ECSPECT_SPECIAL_SIZE_CLASS")
        .unwrap_or_else(|_| "win/windows_resource_activity".into());
    let (uid, class, fixture, known_activities, expected_additional) = match source_class.as_str() {
        "win/windows_resource_activity" => (
            201003_u64,
            "windows_resource",
            "windows-resource-context.json",
            vec![(1_u64, "access")],
            12,
        ),
        "airborne_broadcast_activity" => (
            8002,
            "airborne_broadcast",
            "aircraft-context.json",
            vec![(1, "capture"), (2, "record")],
            20,
        ),
        "drone_flights_activity" => (
            8001,
            "drone_flight",
            "aircraft-context.json",
            vec![(1, "capture"), (2, "record")],
            22,
        ),
        _ => return Err(Error::Invalid("unknown special size class".into())),
    };
    let mut activities = vec![0_u64, 99];
    activities.extend(known_activities.iter().map(|(code, _)| *code));
    activities.sort_unstable();
    let output = env::var_os("ECSPECT_SPECIAL_SIZE_WITNESS")
        .ok_or_else(|| Error::Invalid("special witness path required".into()))?;
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, &format!("ocsf.{source_class}.original_size"))?;
    assert_eq!(plan.identity().source.class_uid, uid);
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<std::collections::BTreeSet<_>>(),
        activities.iter().copied().collect()
    );
    let independent: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/original-size-special").join(fixture),
    )?)?;
    let mut witnesses = Vec::new();
    let mut accepted = 0;
    let mut additional = 0;
    for activity in activities.iter().copied() {
        let action = known_activities
            .iter()
            .find(|(code, _)| *code == activity)
            .map(|(_, action)| *action);
        let mut context = if let Some(action) = action {
            let mut context = independent.clone();
            context["ecspect"]["class"] = json!(class);
            context["ecspect"]["activity"] = json!(action);
            context
        } else {
            json!({"@timestamp":"2026-11-20T12:00:00Z","event":{"dataset":"qualification.original_size.special"},"ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id","reason":if activity==0 {"unknown_value"} else {"unsupported"}}]}}})
        };
        let route = plan
            .routes()
            .iter()
            .find(|r| r.source_activities.contains(&activity))
            .ok_or_else(|| Error::Invalid("missing source activity route".into()))?;
        assert_eq!(
            serde_json::to_value(&route.target)?,
            if let Some(action) = action {
                let domain = if class == "windows_resource" {
                    "endpoint"
                } else {
                    "aviation"
                };
                json!({"kind":"event","definition":format!("events/{domain}/{class}"),"activity":action,"profiles":[]})
            } else {
                json!({"kind":"record","definition":"records/unclassified"})
            }
        );
        let bytes = serde_json::to_vec(&context)?;
        for size in [None, Some(0_i64), Some(9007199254740993), Some(i64::MAX)] {
            let mut source = json!({"class_uid":uid,"activity_id":activity,"raw_data":"é"});
            let mut expected = context.clone();
            if let Some(size) = size {
                source["raw_data_size"] = json!(size);
                expected["event"]["ecspect"]["original"]["size"] = json!(size);
            }
            let raw = serde_json::to_vec(&source)?;
            let result = plan.project(&raw, &bytes)?;
            let candidate = result.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!("activity {activity}: {:?}", result.report.refusal))
            })?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, raw);
            assert_eq!(result.context, bytes);
            assert!(!result.report.complete_source_conversion);
            assert_eq!(result.report.unconverted_source_attributes, ["raw_data"]);
            if size.is_none() || size == Some(i64::MAX) {
                witnesses.push(json!({"activity":activity,"source":source,"context":context,"expected":expected,"candidate":candidate,"candidate_sha256":result.report.candidate_sha256,"effects":result.report.rules}));
            }
            accepted += 1;
        }
        for value in [
            json!(null),
            json!(-1),
            json!("7"),
            json!(9223372036854775808_u64),
        ] {
            refuse(
                &plan,
                &json!({"class_uid":uid,"activity_id":activity,"raw_data_size":value}),
                &context,
                "source_value",
            )?;
        }
        let source = json!({"class_uid":uid,"activity_id":activity,"raw_data_size":0});
        let mut same = context.clone();
        same["event"]["ecspect"]["original"]["size"] = json!(0);
        let same_bytes = serde_json::to_vec(&same)?;
        let source_bytes = serde_json::to_vec(&source)?;
        let result = plan.project(&source_bytes, &same_bytes)?;
        assert_eq!(
            serde_json::from_str::<Value>(
                result
                    .candidate
                    .as_deref()
                    .ok_or_else(|| Error::Invalid("idempotent projection refused".into()))?
            )?,
            same
        );
        assert_eq!(
            serde_json::to_value(result.report.rules[0].effect)?,
            "already_present"
        );
        accepted += 1;
        same["event"]["ecspect"]["original"]["size"] = json!(1);
        refuse(&plan, &source, &same, "target_conflict")?;
        context["event"]["category"] = json!(["invented"]);
        refuse(&plan, &source, &context, "target_invalid")?;
        additional += additional_contexts(&plan, &source, &independent, activity, class, action)?;
    }
    refuse(
        &plan,
        &json!({"class_uid":uid,"activity_id":123456,"raw_data_size":0}),
        &json!({}),
        "source_header",
    )?;
    assert_eq!(accepted, activities.len() * 5);
    assert_eq!(additional, expected_additional);
    fs::write(
        output,
        serde_json::to_vec_pretty(&json!({
            "complete_campaign":true,"complete_source_conversion":false,
            "catalogue_root":root,
            "selected_class":source_class,"source_classes":1,"routes":activities.len(),
            "accepted":accepted,"values_refused":activities.len()*4,"contexts_refused":activities.len(),
            "conflicts_refused":activities.len(),"headers_refused":1,"additional_contexts_refused":additional,
            "families":[{"source_class":source_class,"identity":plan.identity(),"witnesses":witnesses}]
        }))?,
    )?;
    Ok(())
}

fn additional_contexts(
    plan: &ConversionPlan,
    source: &Value,
    independent: &Value,
    activity: u64,
    class: &str,
    action: Option<&str>,
) -> Result<usize, Error> {
    let mut additional = 0;
    if activity == 1 && class == "windows_resource" {
        let mut base = independent.clone();
        base["ecspect"]["class"] = json!("windows_resource");
        base["ecspect"]["activity"] = json!("access");
        for path in [
            "/event/ecspect/actor_observation",
            "/host",
            "/entity/target",
            "/event/type",
            "/ecspect/class",
            "/ecspect/activity",
        ] {
            let mut missing = base.clone();
            let (parent, key) = path
                .rsplit_once('/')
                .ok_or_else(|| Error::Invalid("fixture path".into()))?;
            let object = missing
                .pointer_mut(parent)
                .and_then(Value::as_object_mut)
                .ok_or_else(|| Error::Invalid("fixture parent".into()))?;
            assert!(object.remove(key).is_some());
            refuse(plan, source, &missing, "target_invalid")?;
            additional += 1;
        }
        let mut wrong_owner = base.clone();
        wrong_owner["entity"]["target"][0]["ecspect"]["windows_resource"]["source_ref"] =
            json!("/event/ecspect/source_schema");
        refuse(plan, source, &wrong_owner, "target_invalid")?;
        additional += 1;
        for value in [json!([]), json!(["creation"]), json!("access"), json!(null)] {
            let mut wrong_type = base.clone();
            wrong_type["event"]["type"] = value;
            refuse(plan, source, &wrong_type, "target_invalid")?;
            additional += 1;
        }
        base["event"]["kind"] = json!("asset");
        refuse(plan, source, &base, "target_invalid")?;
        additional += 1;
    }
    if let Some(action) = action.filter(|_| class != "windows_resource") {
        let mut base = independent.clone();
        base["ecspect"]["class"] = json!(class);
        base["ecspect"]["activity"] = json!(action);
        for path in [
            "/event/ecspect/aviation/aircraft",
            "/event/ecspect/aviation/operator_ref",
            "/event/ecspect/user_source_observation",
            "/entity/name",
            "/ecspect/class",
            "/ecspect/activity",
        ] {
            let mut missing = base.clone();
            let (parent, key) = path
                .rsplit_once('/')
                .ok_or_else(|| Error::Invalid("fixture path".into()))?;
            assert!(
                missing
                    .pointer_mut(parent)
                    .and_then(Value::as_object_mut)
                    .ok_or_else(|| Error::Invalid("fixture parent".into()))?
                    .remove(key)
                    .is_some()
            );
            refuse(plan, source, &missing, "target_invalid")?;
            additional += 1;
        }
        for (path, value) in [
            (
                "/event/ecspect/user_source_observation/0/parent_ref",
                json!("/entity"),
            ),
            (
                "/event/ecspect/user_source_observation/0/context",
                json!("device_owner"),
            ),
            (
                "/event/ecspect/aviation/destination_endpoint_ref",
                json!("/destination"),
            ),
            ("/event/kind", json!("asset")),
        ] {
            let mut invalid = base.clone();
            *invalid
                .pointer_mut(path)
                .ok_or_else(|| Error::Invalid("fixture path".into()))? = value;
            refuse(plan, source, &invalid, "target_invalid")?;
            additional += 1;
        }
        if class == "drone_flight" {
            assert!(
                base["event"]["ecspect"]["aviation"]
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("fixture parent".into()))?
                    .remove("destination_endpoint_ref")
                    .is_some()
            );
            refuse(plan, source, &base, "target_invalid")?;
            additional += 1;
        }
    }
    Ok(additional)
}

#[test]
#[ignore = "maintained unmapped special class campaign with independent subject fixtures"]
fn maintained_special_unmapped_routes_and_contexts() -> Result<(), Error> {
    let root = super::unmapped_family::root()?;
    let source_class = env::var("ECSPECT_UNMAPPED_CLASS")
        .map_err(|_| Error::Invalid("special unmapped class required".into()))?;
    let (uid, class, fixture, known, expected_extra) = match source_class.as_str() {
        "win/windows_resource_activity" => (
            201003_u64,
            "windows_resource",
            "windows-resource-context.json",
            vec![(1_u64, "access")],
            12,
        ),
        "airborne_broadcast_activity" => (
            8002,
            "airborne_broadcast",
            "aircraft-context.json",
            vec![(1, "capture"), (2, "record")],
            20,
        ),
        "drone_flights_activity" => (
            8001,
            "drone_flight",
            "aircraft-context.json",
            vec![(1, "capture"), (2, "record")],
            22,
        ),
        _ => return Err(Error::Invalid("unknown special unmapped class".into())),
    };
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, &format!("ocsf.{source_class}.unmapped"))?;
    assert_eq!(plan.identity().source.class_uid, uid);
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<std::collections::BTreeSet<_>>(),
        known.iter().map(|(id, _)| *id).chain([0, 99]).collect()
    );
    let independent: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/original-size-special").join(fixture),
    )?)?;
    let mut reports = Vec::new();
    let mut extra = 0;
    for (activity, action) in known
        .into_iter()
        .map(|(id, action)| (id, Some(action)))
        .chain([(0, None), (99, None)])
    {
        let base = if let Some(action) = action {
            let mut value = independent.clone();
            value["ecspect"]["class"] = json!(class);
            value["ecspect"]["activity"] = json!(action);
            value
        } else {
            json!({"@timestamp":"2026-11-20T12:00:00Z","event":{"dataset":"qualification.unmapped.special"},"ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id","reason":if activity==0 {"unknown_value"} else {"unsupported"}}]}}})
        };
        let mut report = super::unmapped_family::exercise(&plan, uid, activity, &base)?;
        let mut wrong = base.clone();
        wrong["event"]["category"] = json!(["invented"]);
        super::unmapped_family::refuse_context(&plan, uid, activity, &wrong, "target_invalid")?;
        let source = json!({"class_uid":uid,"activity_id":activity,"unmapped":{}});
        let additional =
            additional_contexts(&plan, &source, &independent, activity, class, action)?;
        extra += additional;
        report["context_refused"] = json!(1 + additional);
        reports.push(report);
    }
    assert_eq!(extra, expected_extra);
    super::unmapped_family::write_campaign(
        &root,
        "special",
        vec![json!({"identity":plan.identity(),"routes":reports})],
    )
}

#[test]
#[ignore = "maintained count special class campaign with independent subject fixtures"]
fn maintained_special_count_routes_and_contexts() -> Result<(), Error> {
    let root = super::count_family::root()?;
    let source_class = env::var("ECSPECT_COUNT_CLASS")
        .map_err(|_| Error::Invalid("special unmapped class required".into()))?;
    let (uid, class, fixture, known, expected_extra) = match source_class.as_str() {
        "win/windows_resource_activity" => (
            201003_u64,
            "windows_resource",
            "windows-resource-context.json",
            vec![(1_u64, "access")],
            12,
        ),
        "airborne_broadcast_activity" => (
            8002,
            "airborne_broadcast",
            "aircraft-context.json",
            vec![(1, "capture"), (2, "record")],
            20,
        ),
        "drone_flights_activity" => (
            8001,
            "drone_flight",
            "aircraft-context.json",
            vec![(1, "capture"), (2, "record")],
            22,
        ),
        _ => return Err(Error::Invalid("unknown special unmapped class".into())),
    };
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, &format!("ocsf.{source_class}.count"))?;
    assert_eq!(plan.identity().source.class_uid, uid);
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<std::collections::BTreeSet<_>>(),
        known.iter().map(|(id, _)| *id).chain([0, 99]).collect()
    );
    let independent: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/original-size-special").join(fixture),
    )?)?;
    let mut reports = Vec::new();
    let mut extra = 0;
    for (activity, action) in known
        .into_iter()
        .map(|(id, action)| (id, Some(action)))
        .chain([(0, None), (99, None)])
    {
        let base = if let Some(action) = action {
            let mut value = independent.clone();
            value["ecspect"]["class"] = json!(class);
            value["ecspect"]["activity"] = json!(action);
            value
        } else {
            json!({"@timestamp":"2026-11-20T12:00:00Z","event":{"dataset":"qualification.count.special"},"ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id","reason":if activity==0 {"unknown_value"} else {"unsupported"}}]}}})
        };
        let mut report = super::count_family::exercise(&plan, uid, activity, &base)?;
        let mut wrong = base.clone();
        wrong["event"]["category"] = json!(["invented"]);
        super::count_family::refuse_context(&plan, uid, activity, &wrong, "target_invalid")?;
        let source = json!({"class_uid":uid,"activity_id":activity,"count":1});
        let additional =
            additional_contexts(&plan, &source, &independent, activity, class, action)?;
        extra += additional;
        report["context_refused"] = json!(1 + additional);
        reports.push(report);
    }
    assert_eq!(extra, expected_extra);
    super::count_family::write_campaign(
        &root,
        "special",
        vec![json!({"identity":plan.identity(),"routes":reports})],
    )
}
