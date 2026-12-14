#![forbid(unsafe_code)]

use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::PathBuf};

fn project(plan: &ConversionPlan, source: &Value, context: &Value) -> Result<Option<Value>, Error> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    let proof = AssociationDeclaration {
        source_sha256: hash(&source),
        context_sha256: hash(&context),
        pairs: vec![OccurrencePair {
            source: "/actor".into(),
            target: "/event/ecspect/actor_observation/0".into(),
        }],
    };
    let result = plan.project_with_associations(
        &source,
        &context,
        &BTreeMap::from([("actor_invoker".into(), proof)]),
    )?;
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    assert!(!result.report.complete_source_conversion);
    assert_eq!(result.report.refusal.is_some(), result.candidate.is_none());
    result
        .candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Into::into)
}

#[test]
fn actor_invoking_service_preserves_only_the_original_invocation_owner() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.api_activity.actor_invoking_service")?;
    let fixtures = root.join("fixtures/actor-application");
    let base_source: Value = serde_json::from_slice(&fs::read(fixtures.join("raw.json"))?)?;
    let base_context: Value = serde_json::from_slice(&fs::read(fixtures.join("expected.json"))?)?;
    for (activity, action) in [
        (1, "create"),
        (2, "read"),
        (3, "update"),
        (4, "delete"),
        (0, "unknown"),
        (99, "custom"),
    ] {
        let mut source = base_source.clone();
        source["activity_id"] = json!(activity);
        source["actor"]["invoked_by"] = json!(" Scheduler Ω ");
        if activity == 99 {
            source["activity_name"] = json!("Custom API operation");
        }
        let mut context = base_context.clone();
        context["event"]["action"] = json!(format!("provider.{action}_resource"));
        if matches!(activity, 0 | 99) {
            let metadata = context["ecspect"]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("Missing fixture metadata".into()))?;
            metadata.remove("class");
            metadata.remove("activity");
            metadata.insert(
                "normalization".into(),
                json!({"unmapped":[{
                    "source_field":"activity_id",
                    "reason":if activity == 0 {"unknown_value"} else {"unsupported"}
                }]}),
            );
        } else {
            context["ecspect"]["activity"] = json!(action);
        }
        context["service"]["origin"][0]["name"] = source["actor"]["invoked_by"].clone();
        context["service"]["origin"]
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("Missing origin service array".into()))?
            .push(json!({"id":"invoking-service"}));
        context["event"]["ecspect"]["actor_observation"][0]["invoked_by_ref"] =
            json!("/service/origin/2/name");
        let mut expected = context.clone();
        expected["service"]["origin"][2]["name"] = source["actor"]["invoked_by"].clone();
        assert_eq!(
            project(&plan, &source, &context)?,
            Some(expected.clone()),
            "activity {activity}"
        );
        assert_eq!(project(&plan, &source, &expected)?, Some(expected));

        let mut wrong_role = context.clone();
        wrong_role["event"]["ecspect"]["actor_observation"][0]["invoked_by_ref"] =
            json!("/service/name");
        assert_eq!(project(&plan, &source, &wrong_role)?, None);
        let mut wrong_identity = source.clone();
        wrong_identity["actor"]["app_uid"] = json!("wrong-client");
        assert_eq!(project(&plan, &wrong_identity, &context)?, None);
        let mut occupied = context;
        occupied["service"]["origin"][2]["name"] = json!("different");
        assert_eq!(project(&plan, &source, &occupied)?, None);
    }
    Ok(())
}
