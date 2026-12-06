use ecspect_core::{Error, documentation::NativeDocumentation};
use std::path::Path;

#[test]
fn native_documentation_preserves_meaning_examples_and_source_identity() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let docs = NativeDocumentation::load(&root)?;
    assert_eq!(docs.len(), 2614);
    let exit = docs
        .get("process.exit_code")
        .ok_or_else(|| Error::Invalid("missing exit definition".into()))?;
    assert_eq!(exit.kind, "long");
    assert_eq!(
        exit.description,
        "The exit code of the process, if this is a termination event. The field should be absent if there is no exit code for the event (e.g. process start)."
    );
    assert_eq!(exit.short, "The exit code of the process.");
    assert_eq!(
        exit.annotations.get("example"),
        Some(&serde_json::json!(137))
    );
    assert_eq!(exit.ecs_version, "9.5.0");
    assert_eq!(
        exit.source_sha256,
        "bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4"
    );
    assert_eq!(exit.nickel_sha256.len(), 64);
    let parent = docs
        .get("process.parent.exit_code")
        .ok_or_else(|| Error::Invalid("missing parent definition".into()))?;
    assert!(std::ptr::eq(exit.description, parent.description));
    assert!(docs.get("process.command_line.text").is_none());
    assert!(docs.get("invented.field").is_none());
    assert_eq!(docs.fields().count(), 2614);
    Ok(())
}
