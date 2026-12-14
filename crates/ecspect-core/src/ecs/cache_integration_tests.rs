use super::{EcsReference, embedded_reference};
use crate::{Error, evaluate_expression};
use std::{env, fs, path::PathBuf};

const ORIGINAL: &str = include_str!("../../reference/ecs/9.5.0.ncl");

#[test]
fn cached_reference_preserves_every_field_and_returned_instances_are_owned() -> Result<(), Error> {
    let expected: EcsReference = serde_json::from_value(evaluate_expression(ORIGINAL)?)?;
    let mut loaded = EcsReference::load()?;
    assert_eq!(loaded.version(), expected.version());
    assert_eq!(loaded.source_sha256(), expected.source_sha256());
    assert_eq!(loaded.fields.len(), expected.fields.len());
    for ((path, field), (actual_path, actual)) in expected.fields.iter().zip(&loaded.fields) {
        assert_eq!(actual_path, path);
        assert_eq!(actual.kind, field.kind);
        assert_eq!(actual.many, field.many);
        assert_eq!(actual.values, field.values);
        assert_eq!(actual.object_type, field.object_type);
        assert_eq!(actual.multi_fields, field.multi_fields);
        assert_eq!(
            loaded.mapping_parameters(path)?,
            expected.mapping_parameters(path)?
        );
    }
    loaded
        .fields
        .get_mut("process.pid")
        .ok_or_else(|| Error::Invalid("missing fixture field".into()))?
        .kind = "keyword".into();
    assert_eq!(loaded.field_type("process.pid"), Some("keyword"));
    let again = EcsReference::load()?;
    assert_eq!(again.field_type("process.pid"), Some("long"));
    assert!(std::ptr::eq(embedded_reference()?, embedded_reference()?));
    Ok(())
}

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_warm_embedded_reference_never_masks_changed_or_invalid_supplied_files() -> Result<(), Error> {
    EcsReference::load()?;
    let parent = PathBuf::from(
        env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("test run required".into()))?,
    );
    let root = parent.join(format!("cached-reference-{}", std::process::id()));
    fs::create_dir(&root)?;
    let fixture = Fixture(root);
    fs::create_dir_all(fixture.0.join("reference/ecs"))?;
    let path = fixture.0.join("reference/ecs/9.5.0.ncl");
    fs::write(&path, ORIGINAL)?;
    EcsReference::check_root(&fixture.0)?;
    fs::write(&path, format!("({ORIGINAL}) & {{injected=true}}"))?;
    assert!(
        matches!(EcsReference::check_root(&fixture.0), Err(Error::Invalid(ref message)) if message.contains("root ECS reference differs"))
    );
    fs::write(&path, "{broken =")?;
    assert!(matches!(
        EcsReference::check_root(&fixture.0),
        Err(Error::Nickel(_))
    ));
    fs::write(
        &path,
        format!("# equivalent expression, different file bytes\n{ORIGINAL}"),
    )?;
    EcsReference::check_root(&fixture.0)?;
    fs::write(&path, ORIGINAL)?;
    EcsReference::check_root(&fixture.0)?;
    Ok(())
}

#[test]
fn exact_reference_reads_the_current_import_target_before_reusing_the_sdk_value()
-> Result<(), Error> {
    let parent = env::var_os("ECSPECT_TEST_RUN")
        .ok_or_else(|| Error::Invalid("test run required".into()))?;
    let root = PathBuf::from(parent).join(format!("reference-import-{}", std::process::id()));
    fs::create_dir(&root)?;
    let fixture = Fixture(root);
    let supplied = fixture.0.join("reference/ecs/9.5.0.ncl");
    let target = fixture
        .0
        .join("crates/ecspect-core/reference/ecs/9.5.0.ncl");
    fs::create_dir_all(fixture.0.join("reference/ecs"))?;
    fs::create_dir_all(fixture.0.join("crates/ecspect-core/reference/ecs"))?;
    fs::write(
        &supplied,
        "import \"../../crates/ecspect-core/reference/ecs/9.5.0.ncl\"\n",
    )?;
    fs::write(&target, ORIGINAL)?;
    assert!(super::exact_source(&supplied)?);
    EcsReference::check_root(&fixture.0)?;
    let changed = ORIGINAL.replacen("keyword", "boolean", 1);
    assert_eq!(changed.len(), ORIGINAL.len());
    fs::write(&target, changed)?;
    assert!(!super::exact_source(&supplied)?);
    assert!(EcsReference::check_root(&fixture.0).is_err());
    fs::write(&supplied, format!("# equivalent source\n{ORIGINAL}"))?;
    assert!(!super::exact_source(&supplied)?);
    EcsReference::check_root(&fixture.0)?;
    Ok(())
}
