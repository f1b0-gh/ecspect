#![forbid(unsafe_code)]

use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::PathBuf};

fn project(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    actor: &str,
) -> Result<Option<Value>, Error> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    let associations = BTreeMap::from([(
        "actor_application".to_owned(),
        AssociationDeclaration {
            source_sha256: hash(&source),
            context_sha256: hash(&context),
            pairs: vec![OccurrencePair {
                source: "/actor".to_owned(),
                target: actor.to_owned(),
            }],
        },
    )]);
    let result = plan.project_with_associations(&source, &context, &associations)?;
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
fn actor_client_uid_uses_the_original_named_application() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.api_activity.actor_application_uid")?;
    let fixtures = root.join("fixtures/actor-application");
    let base: Value = serde_json::from_slice(&fs::read(fixtures.join("raw.json"))?)?;
    let original: Value = serde_json::from_slice(&fs::read(fixtures.join("expected.json"))?)?;
    let actor = "/event/ecspect/actor_observation/0";
    for (activity, action) in [
        (1, "create"),
        (2, "read"),
        (3, "update"),
        (4, "delete"),
        (0, "unknown"),
        (99, "custom"),
    ] {
        let mut source = base.clone();
        source["activity_id"] = json!(activity);
        source["actor"]["app_uid"] = json!(" 0007 Ω ");
        source["actor"]["application"] = json!({"uid":" 0007 Ω ","name":"Client Ω"});
        if activity == 99 {
            source["activity_name"] = json!("Custom API operation");
        }
        let mut expected = original.clone();
        expected["event"]["action"] = json!(format!("provider.{action}_resource"));
        if matches!(activity, 0 | 99) {
            let metadata = expected["ecspect"]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("Missing fixture metadata".into()))?;
            metadata.remove("class");
            metadata.remove("activity");
            metadata.insert(
                "normalization".to_owned(),
                json!({"unmapped":[{
                    "source_field":"activity_id",
                    "reason":if activity == 0 {"unknown_value"} else {"unsupported"}
                }]}),
            );
        } else {
            expected["ecspect"]["activity"] = json!(action);
        }
        expected["service"]["origin"][1]["id"] = source["actor"]["app_uid"].clone();
        let mut context = expected.clone();
        context["service"]["origin"][1]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("Missing fixture origin service".into()))?
            .remove("id");
        assert_eq!(
            project(&plan, &source, &context, actor)?,
            Some(expected.clone()),
            "activity {activity}"
        );
        assert_eq!(
            project(&plan, &source, &expected, actor)?,
            Some(expected.clone())
        );

        let mut decoy = context.clone();
        decoy["service"]["origin"][0]["name"] = source["actor"]["app_name"].clone();
        decoy["event"]["ecspect"]["application_observation"][0]["name_ref"] =
            json!("/service/origin/0/name");
        assert_eq!(project(&plan, &source, &decoy, actor)?, None);
        let mut other_actor = context.clone();
        let duplicate = other_actor["event"]["ecspect"]["actor_observation"][0].clone();
        other_actor["event"]["ecspect"]["actor_observation"]
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("Missing actor occurrence array".into()))?
            .push(duplicate);
        assert_eq!(
            project(
                &plan,
                &source,
                &other_actor,
                "/event/ecspect/actor_observation/1"
            )?,
            None
        );
        let mut contradictory = source.clone();
        contradictory["actor"]["application"]["uid"] = json!("different");
        assert_eq!(project(&plan, &contradictory, &context, actor)?, None);
        let mut missing_witness = source.clone();
        missing_witness["actor"]["app_name"] = json!(" ");
        missing_witness["actor"]["application"]["name"] = json!(" ");
        assert_eq!(project(&plan, &missing_witness, &context, actor)?, None);
        let mut occupied = expected;
        occupied["service"]["origin"][1]["id"] = json!("occupied");
        assert_eq!(project(&plan, &source, &occupied, actor)?, None);
    }
    Ok(())
}
