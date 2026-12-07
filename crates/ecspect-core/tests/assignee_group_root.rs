//! Complete source group facts and their explicit assignment must be constructed together.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{FreshLinkedRecordPlan, FreshRecordPreconditions},
    evaluate,
    validation::{Selection, ValidationPlan},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn fresh_assignee_identity_and_assignment_match_independent_complete_output() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/assignee-group/fixture.json"),
    )?)?;
    let catalogue = Catalogue::load(&root)?;
    let selection: Selection = serde_json::from_value(fixture["selection"].clone())?;
    let native = ValidationPlan::compile(&catalogue, &selection)?;
    let source = serde_json::to_vec(&fixture["source"])?;
    let context = serde_json::to_vec(&fixture["context"])?;
    for document in [&context, &serde_json::to_vec(&fixture["expected"])?] {
        let report = native.validate_raw(document)?;
        assert!(report.structure_valid(), "{:?}", report.diagnostics);
    }
    let reference = evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
    let plan = FreshLinkedRecordPlan::compile(
        &fixture["declaration"],
        &reference,
        "detection_finding",
        &native,
    )?;
    let proof = FreshRecordPreconditions {
        source_sha256: digest(&source),
        context_sha256: digest(&context),
    };
    let converted = plan.project(&source, &context, &proof).map_err(|error| {
        Error::Invalid(format!("complete assignee conversion refused: {error:?}"))
    })?;
    let result: Value = serde_json::from_str(&converted.candidate)?;
    assert_eq!(result, fixture["expected"]);
    assert_eq!(result["group"][0], fixture["context"]["group"][0]);
    assert_eq!(source, serde_json::to_vec(&fixture["source"])?);
    assert_eq!(context, serde_json::to_vec(&fixture["context"])?);
    assert_eq!(converted.source_sha256, proof.source_sha256);
    assert_eq!(converted.context_sha256, proof.context_sha256);
    assert_eq!(
        converted.candidate_sha256,
        digest(converted.candidate.as_bytes())
    );
    assert!(converted.unconverted_source_paths.is_empty());
    assert_eq!(converted.roots.len(), 1);
    assert_eq!(converted.roots[0].source, "/assignee_group");
    assert_eq!(converted.roots[0].target, "/group/1");
    assert!(converted.references.iter().any(|pair| {
        pair.source == "/assignee_group"
            && pair.target == "/event/ecspect/finding_context/assignee_group_ref"
    }));
    assert!(
        native
            .validate_raw(converted.candidate.as_bytes())?
            .structure_valid()
    );
    boundaries(&fixture, &reference, &native)?;
    Ok(())
}
// Independent examples: the expected group is written explicitly for each identity form.
fn boundaries(fixture: &Value, reference: &Value, native: &ValidationPlan) -> Result<(), Error> {
    use ecspect_core::conversion::Refusal;
    use serde_json::json;
    let declaration = &fixture["declaration"];
    let plan = FreshLinkedRecordPlan::compile(declaration, reference, "detection_finding", native)?;
    let run = |source: &Value, context: &Value| -> Result<_, Error> {
        let mut complete_source = source.clone();
        complete_source["class_uid"] = fixture["source"]["class_uid"].clone();
        complete_source["activity_id"] = fixture["source"]["activity_id"].clone();
        let source = serde_json::to_vec(&complete_source)?;
        let context = serde_json::to_vec(context)?;
        let proof = FreshRecordPreconditions {
            source_sha256: digest(&source),
            context_sha256: digest(&context),
        };
        Ok(plan.project(&source, &context, &proof))
    };
    let require_projection = |case: &str, source: &Value, context: &Value| {
        run(source, context)?.map_err(|error| Error::Invalid(format!("{case}: {error:?}")))
    };
    let cases = [
        (
            json!({"name":"only name"}),
            json!({"name":"only name","ecspect":{"context":{"role":"assignee_group"}}}),
        ),
        (
            json!({"uid":"u"}),
            json!({"id":["u"],"ecspect":{"context":{"role":"assignee_group"},"identity":{"layout":"producer"}}}),
        ),
        (
            json!({"name":"n","uid_alt":"a"}),
            json!({"name":"n","id":["a"],"ecspect":{"context":{"role":"assignee_group"},"identity":{"layout":"alternate"}}}),
        ),
        (
            json!({"uid":"u","uid_alt":"a"}),
            json!({"id":["u","a"],"ecspect":{"context":{"role":"assignee_group"},"identity":{"layout":"producer_alternate"}}}),
        ),
        (
            json!({"uid":"u","uid_numeric":9223372036854775807_i64}),
            json!({"id":["u","9223372036854775807"],"ecspect":{"context":{"role":"assignee_group"},"identity":{"layout":"producer_numeric"}}}),
        ),
        (
            json!({"uid":"u","uid_numeric":9007199254740993_i64}),
            json!({"id":["u","9007199254740993"],"ecspect":{"context":{"role":"assignee_group"},"identity":{"layout":"producer_numeric"}}}),
        ),
        (
            json!({"uid":"u","privileges":[]}),
            json!({"id":["u"],"ecspect":{"context":{"role":"assignee_group"},"identity":{"layout":"producer"},"group":{"privileges":[],"privilege_layout":"reported"}}}),
        ),
    ];
    for (group, expected_group) in cases {
        let source = json!({"assignee_group":group});
        let result = require_projection(
            &format!("independent valid source {source}"),
            &source,
            &fixture["context"],
        )?;
        let mut expected = fixture["expected"].clone();
        expected["group"][1] = expected_group;
        assert_eq!(
            serde_json::from_str::<Value>(&result.candidate)?,
            expected,
            "{source}"
        );
        assert!(result.unconverted_source_paths.is_empty());
    }
    // Nulls, wrong cardinalities/types, missing UID companion and exact integer bounds.
    for bad in [
        json!({}),
        json!({"uid_alt":"a"}),
        json!({"name":"n","uid_numeric":2}),
        json!({"uid":null}),
        json!({"uid":7}),
        json!({"uid":"u","uid_alt":null}),
        json!({"uid":"u","uid_numeric":null}),
        json!({"uid":"u","uid_numeric":1.5}),
        json!({"uid":"u","uid_numeric":9223372036854775808_u64}),
        json!({"uid":"u","privileges":null}),
        json!({"uid":"u","privileges":"read"}),
        json!({"uid":"u","privileges":[1]}),
        json!({"uid":"u","domain":false}),
        json!({"uid":"u","desc":[]}),
        json!({"uid":"u","type":{}}),
        json!(null),
        json!([]),
    ] {
        assert!(
            run(&json!({"assignee_group":bad}), &fixture["context"])?.is_err(),
            "accepted {bad}"
        );
    }
    let mut unknown = fixture["source"].clone();
    unknown["assignee_group"]["not_mapped"] = json!({"keep":"visible"});
    let result = require_projection("unknown is reported", &unknown, &fixture["context"])?;
    assert!(
        result
            .unconverted_source_paths
            .iter()
            .any(|p| p == "/assignee_group/not_mapped")
    );
    assert_eq!(
        serde_json::from_str::<Value>(&result.candidate)?,
        fixture["expected"]
    );
    let absent = require_projection("absence is preserved", &json!({}), &fixture["context"])?;
    assert_eq!(
        serde_json::from_str::<Value>(&absent.candidate)?,
        fixture["context"]
    );
    assert!(absent.roots.is_empty() && absent.references.is_empty());
    assert_eq!(absent.absent, vec!["/assignee_group"]);
    // An assignment supplied by the caller is never silently reused, even when equal.
    let mut assigned = fixture["context"].clone();
    assigned["group"][0] = fixture["expected"]["group"][1].clone();
    assigned["event"]["ecspect"]["finding_context"]["assignee_group_ref"] = json!("/group/0");
    assert!(
        native
            .validate_raw(&serde_json::to_vec(&assigned)?)?
            .structure_valid()
    );
    assert!(matches!(
        run(&fixture["source"], &assigned)?,
        Err(Refusal::TargetConflict)
    ));
    assert_eq!(
        serde_json::from_str::<Value>(
            &require_projection("absent preserves assignment", &json!({}), &assigned)?.candidate
        )?,
        assigned
    );
    assigned["event"]["ecspect"]["finding_context"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("The finding context fixture must be an object".into()))?
        .remove("assignee_group_ref");
    let equal = require_projection(
        "equal unrelated objects remain distinct",
        &fixture["source"],
        &assigned,
    )?;
    let equal: Value = serde_json::from_str(&equal.candidate)?;
    assert_eq!(equal["group"][0], equal["group"][1]);
    assert_eq!(
        equal["event"]["ecspect"]["finding_context"]["assignee_group_ref"],
        "/group/1"
    );
    let mut scalar = fixture["context"].clone();
    scalar["group"] = scalar["group"][0].clone();
    let moved = require_projection("scalar original pool", &fixture["source"], &scalar)?;
    assert_eq!(
        serde_json::from_str::<Value>(&moved.candidate)?,
        fixture["expected"]
    );
    assert_eq!(moved.context_relocations.len(), 1);
    assert_eq!(moved.context_relocations[0].source, "/group");
    assert_eq!(moved.context_relocations[0].target, "/group/0");
    let source = serde_json::to_vec(&fixture["source"])?;
    let context = serde_json::to_vec(&fixture["context"])?;
    for proof in [
        FreshRecordPreconditions {
            source_sha256: "stale".into(),
            context_sha256: digest(&context),
        },
        FreshRecordPreconditions {
            source_sha256: digest(&source),
            context_sha256: "stale".into(),
        },
    ] {
        assert!(matches!(
            plan.project(&source, &context, &proof),
            Err(Refusal::Association)
        ));
    }
    assert!(
        serde_json::from_value::<FreshRecordPreconditions>(
            json!({"source_sha256":digest(&source)})
        )
        .is_err()
    );
    let invalid_number =
        br#"{"class_uid":2004,"assignee_group":{"uid":"u","uid_numeric":-9223372036854775809}}"#;
    let proof = FreshRecordPreconditions {
        source_sha256: digest(invalid_number),
        context_sha256: digest(&context),
    };
    assert!(matches!(
        plan.project(invalid_number, &context, &proof),
        Err(Refusal::SourceValue)
    ));
    for invalid_header in [
        json!({"assignee_group":{"name":"n"}}),
        json!({"class_uid":2005,"assignee_group":{"name":"n"}}),
        json!({"class_uid":"2004","assignee_group":{"name":"n"}}),
    ] {
        let source = serde_json::to_vec(&invalid_header)?;
        let proof = FreshRecordPreconditions {
            source_sha256: digest(&source),
            context_sha256: digest(&context),
        };
        assert!(matches!(
            plan.project(&source, &context, &proof),
            Err(Refusal::SourceValue)
        ));
    }
    let oversized = vec![b' '; 1024 * 1024 + 1];
    let proof = FreshRecordPreconditions {
        source_sha256: digest(&oversized),
        context_sha256: digest(&context),
    };
    assert!(matches!(
        plan.project(&oversized, &context, &proof),
        Err(Refusal::OutputLimit)
    ));
    let mut required = reference.clone();
    required["objects"]["group"]["attributes"]["uid"]["requirement"] = json!("required");
    let required =
        FreshLinkedRecordPlan::compile(declaration, &required, "detection_finding", native)?;
    let source = br#"{"class_uid":2004,"assignee_group":{"name":"n"}}"#;
    let proof = FreshRecordPreconditions {
        source_sha256: digest(source),
        context_sha256: digest(&context),
    };
    assert!(matches!(
        required.project(source, &context, &proof),
        Err(Refusal::SourceValue)
    ));
    for (pointer, value) in [
        ("/scope/1", json!("not_an_assignee_role")),
        ("/identity/tags/producer", json!("wrong_layout")),
        ("/identity/tags/alternate", json!("producer")),
        ("/identity/target", json!("name")),
        ("/identity/alternate", json!("desc.bad")),
        ("/root_reference/binding", json!("not_a_binding")),
        ("/root_reference/field", json!("group.name")),
        ("/presence_constants/0/source", json!("missing_source")),
        ("/presence_constants/0/target", json!("name")),
        ("/presence_constants/0/value", json!("not_reported")),
        ("/source_object", json!("user")),
        ("/fields/0/target", json!("ecspect.group.privileges")),
    ] {
        let mut bad = declaration.clone();
        *bad.pointer_mut(pointer).ok_or_else(|| {
            Error::Invalid(format!("Missing declaration fixture member {pointer}"))
        })? = value;
        assert!(
            FreshLinkedRecordPlan::compile(&bad, reference, "detection_finding", native).is_err(),
            "accepted {pointer}: {bad}"
        );
    }
    Ok(())
}
