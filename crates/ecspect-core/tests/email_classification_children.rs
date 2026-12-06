//! Distinct classification/discovery owners; source forms and exact positions survive.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};

fn declaration() -> Result<Value, Error> {
    let mut value: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    value["anchored_record_groups"][0]["children"] = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/children.json"
    ))?;
    Ok(value)
}
fn compile(catalogue: &Catalogue, value: &Value) -> Result<ConversionPlan, Error> {
    let expression = format!(
        "std.deserialize 'Json {}",
        serde_json::to_string(&serde_json::to_string(value)?)?
    );
    ConversionPlan::compile(catalogue, expression.as_bytes())
}
fn activity(v: &mut Value, id: u64) {
    if (1..=5).contains(&id) {
        v["ecspect"]["activity"] = json!(match id {
            1 => "send",
            2 => "receive",
            3 => "scan",
            4 => "trace",
            _ => "relay",
        });
    } else {
        if let Some(m) = v["ecspect"].as_object_mut() {
            m.remove("class");
            m.remove("activity");
        }
        v["ecspect"]["normalization"] = json!({"unmapped":[{"source_field":"activity_id","reason":"unknown_value","source_value":id.to_string()}]});
    }
}
#[test]
fn nested_classifications_keep_discoveries_occurrences_and_source_origins_separate()
-> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let started = Instant::now();
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.email_activity.classifications",
    )?;
    eprintln!(
        "children_preparation_seconds={:.3}",
        started.elapsed().as_secs_f64()
    );
    let assertions = Instant::now();
    let source: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/source.json"
    ))?;
    let context: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/context.json"
    ))?;
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/expected.json"
    ))?;
    for id in [1, 2, 3, 4, 5, 0, 99] {
        let mut src = source.clone();
        src["activity_id"] = json!(id);
        let mut ctx = context.clone();
        activity(&mut ctx, id);
        let mut want = expected.clone();
        activity(&mut want, id);
        src["email"]["data_classification"]["discovery_details"] = json!([
            {"type":"email","value":"alice","count":"EXACT_COUNT",
             "occurrence_details":{"cell_name":"A2"},
             "occurrences":[{"json_path":"$.a","row_number":"EXACT_ROW"},{"json_path":"$.a","row_number":"EXACT_ROW"}]},
            {"type":"empty","count":-2,"occurrences":[]}]);
        src["email"]["data_classifications"][0]["discovery_details"] = json!([
            {"type":"phone","occurrences":[{"cell_name":"B5","column_number":7}]}]);
        src["email"]["data_classifications"][1]["discovery_details"] = json!([]);
        want["email"]["ecspect"]["classification"][0]["discoveries"] = json!([
            {"information_type":"email","value":"alice","count_decimal":"100000000000000000000",
             "occurrences":[{"cell_name":"A2"},{"json_path":"$.a","row_number_decimal":"9223372036854775808"},{"json_path":"$.a","row_number_decimal":"9223372036854775808"}],
             "occurrence_ref":"/email/ecspect/classification/0/discoveries/0/occurrences/0",
             "occurrence_refs":["/email/ecspect/classification/0/discoveries/0/occurrences/1","/email/ecspect/classification/0/discoveries/0/occurrences/2"]},
            {"information_type":"empty","count":-2,"occurrences":[],"occurrence_refs":[]}]);
        want["email"]["ecspect"]["classification"][1]["discoveries"] = json!([
            {"information_type":"phone","occurrences":[{"cell_name":"B5","column_number":7}],
             "occurrence_refs":["/email/ecspect/classification/1/discoveries/0/occurrences/0"]}]);
        want["email"]["ecspect"]["classification"][2]["discoveries"] = json!([]);
        let encode = |value: &Value| -> Result<String, Error> {
            Ok(serde_json::to_string(value)?
                .replace("\"EXACT_COUNT\"", "1e20")
                .replace("\"EXACT_ROW\"", "9223372036854775808"))
        };
        let raw = encode(&src)?;
        let ctxbytes = serde_json::to_vec(&ctx)?;
        let out = plan.project(raw.as_bytes(), &ctxbytes)?;
        assert!(!out.report.complete_source_conversion);
        assert_eq!(out.original, raw.as_bytes());
        assert_eq!(out.context, ctxbytes);
        assert_eq!(
            out.candidate
                .as_deref()
                .map(serde_json::from_str::<Value>)
                .transpose()?,
            Some(want.clone()),
            "{}",
            serde_json::to_string(&out.report)?
        );
        assert!(
            out.report
                .target_validation
                .as_ref()
                .is_some_and(|r| r.structure_valid())
        );
        assert!(serde_json::to_value(&out.report)?["anchored_record_groups"][0]["unconverted_source_paths"].as_array().is_some_and(Vec::is_empty));
        let replaybytes = serde_json::to_vec(&want)?;
        let replay = plan.project(raw.as_bytes(), &replaybytes)?;
        assert_eq!(
            replay
                .candidate
                .as_deref()
                .map(serde_json::from_str::<Value>)
                .transpose()?,
            Some(want.clone())
        );
        let mut wrong = want.clone();
        wrong["email"]["ecspect"]["classification"][0]["discoveries"][0]["occurrence_ref"] =
            json!("/email/ecspect/classification/1/discoveries/0/occurrences/0");
        assert!(
            plan.project(raw.as_bytes(), &serde_json::to_vec(&wrong)?)?
                .candidate
                .is_none()
        );
        for (pointer, value) in [
            ("/email/data_classification/discovery_details", Value::Null),
            ("/email/data_classification/discovery_details", json!({})),
            (
                "/email/data_classification/discovery_details/0/occurrences",
                json!([{}]),
            ),
            (
                "/email/data_classification/discovery_details/0/occurrence_details",
                json!([]),
            ),
            (
                "/email/data_classification/discovery_details/0/count",
                json!(1.5),
            ),
            (
                "/email/data_classification/discovery_details/0/occurrences",
                json!([{"row_number":null}]),
            ),
        ] {
            let mut bad = src.clone();
            *bad.pointer_mut(pointer)
                .ok_or_else(|| Error::Invalid("child fixture path".into()))? = value;
            let raw = encode(&bad)?;
            let out = plan.project(raw.as_bytes(), &ctxbytes)?;
            assert!(out.candidate.is_none(), "{pointer}");
            assert_eq!(
                serde_json::to_value(&out.report)?["refusal"],
                "source_value"
            );
        }
        let mut unknown = src.clone();
        unknown["email"]["data_classification"]["discovery_details"][0]["occurrences"][0]["unknown/key~"] =
            json!({"kept":"raw"});
        let raw = encode(&unknown)?;
        let out = plan.project(raw.as_bytes(), &ctxbytes)?;
        assert_eq!(
            out.candidate
                .as_deref()
                .map(serde_json::from_str::<Value>)
                .transpose()?,
            Some(want)
        );
        assert_eq!(
            serde_json::to_value(&out.report)?["anchored_record_groups"][0]["unconverted_source_paths"],
            json!(["/email/data_classification/discovery_details/0/occurrences/0/unknown~1key~0"])
        );
    }
    for discovery in [
        json!([{"value":"x".repeat(600_000)}]),
        json!([{"occurrences":vec![json!({"cell_name":"A"});4094]}]),
    ] {
        let mut large = source.clone();
        large["email"]["data_classification"]["discovery_details"] = discovery;
        let raw = serde_json::to_vec(&large)?;
        assert!(raw.len() < 1024 * 1024);
        let bytes = serde_json::to_vec(&context)?;
        let out = plan.project(&raw, &bytes)?;
        assert!(out.candidate.is_none());
        assert_eq!(
            serde_json::to_value(&out.report)?["refusal"],
            "output_limit"
        );
    }
    eprintln!(
        "children_assertion_seconds={:.3}",
        assertions.elapsed().as_secs_f64()
    );
    Ok(())
}

#[test]
fn nested_declarations_refuse_wrong_native_binding_shape_and_overlapping_members()
-> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    for (path, value) in [
        (
            "/anchored_record_groups/0/children/0/target_collection",
            json!("classification_sources"),
        ),
        (
            "/anchored_record_groups/0/children/0/source_record",
            json!("occurrence_details"),
        ),
        (
            "/anchored_record_groups/0/children/0/children/0/collection_reference/binding",
            json!("email_classification_source_list_refs"),
        ),
        (
            "/anchored_record_groups/0/children/0/children/0/collection_reference/field",
            json!("occurrence_ref"),
        ),
        (
            "/anchored_record_groups/0/children/0/integers/0/decimal/target",
            json!("value"),
        ),
    ] {
        let mut value_spec = declaration()?;
        *value_spec
            .pointer_mut(path)
            .ok_or_else(|| Error::Invalid("nested negative declaration path".into()))? = value;
        assert!(compile(&catalogue, &value_spec).is_err(), "{path}");
    }
    Ok(())
}
