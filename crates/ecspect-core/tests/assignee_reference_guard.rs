//! The constructor must prove that the exact reference occurrence is active.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{FreshLinkedRecordPlan, FreshRecordPreconditions},
    evaluate,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};
struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn hash(raw: &[u8]) -> String {
    Sha256::digest(raw)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
#[test]
fn fresh_assignment_requires_the_exact_active_source_variant() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let directory =
        std::env::temp_dir().join(format!("ecspect-assignee-guard-{}", std::process::id()));
    fs::create_dir(&directory)?;
    let fixture = Fixture(directory);
    fs::create_dir(fixture.0.join("catalogue"))?;
    let mut entries =
        vec!["{id=\"records/guard\",kind=\"record\",module=\"guard.ncl\"}".to_owned()];
    for name in ["group_context", "group_details", "group_identity_metadata"] {
        entries.push(format!(
            "{{id=\"objects/extensions/{name}\",kind=\"extension_object\",module=\"{name}.ncl\"}}"
        ));
        let path = root.join(format!("catalogue/objects/extensions/{name}/main.ncl"));
        fs::write(
            fixture.0.join(format!("catalogue/{name}.ncl")),
            format!("import {}", serde_json::to_string(&path)?),
        )?;
    }
    fs::write(
        fixture.0.join("catalogue/manifest.ncl"),
        format!(
            "{{format_version=1,ecs_version=\"9.5.0\",entries=[{}]}}",
            entries.join(",")
        ),
    )?;
    let path = root.join("catalogue/library/catalogue/finding-body/groups.ncl");
    let schema = format!("let groups = import {} in\n", serde_json::to_string(&path)?)
        + r#"{
      record="guard",
      schema={format_version=1,
        fields=groups.fields & {event={cardinality="scalar",fields={action={cardinality="scalar"},id={cardinality="scalar"}},
          variant={field="action",cases={selected={},other={}}}}},
        record_references={guarded_assignment={
          source={root="event",variant="selected",descend=[{field="id"}]},
          target={root="group",variant="assignee_group"}
        }}
      }
    }"#;
    fs::write(fixture.0.join("catalogue/guard.ncl"), schema)?;
    let native = ValidationPlan::compile(
        &Catalogue::load(&fixture.0)?,
        &Selection::Record {
            definition: "records/guard".into(),
        },
    )?;
    let data: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/assignee-group/fixture.json"),
    )?)?;
    let mut declaration = data["declaration"].clone();
    declaration["root_reference"] = json!({"binding":"guarded_assignment","field":"event.id"});
    let reference = evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
    let plan =
        FreshLinkedRecordPlan::compile(&declaration, &reference, "detection_finding", &native)?;
    let source = serde_json::to_vec(&data["source"])?;
    for action in ["selected", "other"] {
        let context = json!({"event":{"action":action},"group":data["context"]["group"]});
        let expected =
            json!({"event":{"action":action,"id":"/group/1"},"group":data["expected"]["group"]});
        // Both are valid ordinary data: the inactive event.id is not a reference.
        assert!(
            native
                .validate_raw(&serde_json::to_vec(&expected)?)?
                .structure_valid()
        );
        let raw = serde_json::to_vec(&context)?;
        let proof = FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: hash(&raw),
        };
        let projected = plan.project(&source, &raw, &proof);
        if action == "selected" {
            let candidate =
                projected.map_err(|e| Error::Invalid(format!("active source refused: {e:?}")))?;
            assert_eq!(
                serde_json::from_str::<Value>(&candidate.candidate)?,
                expected
            );
        } else {
            assert!(
                projected.is_err(),
                "inactive reference source was silently written"
            );
        }
    }
    Ok(())
}
