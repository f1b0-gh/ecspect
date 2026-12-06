use serde_json::Value;
use std::{path::Path, process::Command};

#[test]
fn cli_exposes_native_meaning_and_refuses_an_unknown_field()
-> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let execute = |field: &str| {
        Command::new(env!("CARGO_BIN_EXE_ecspect"))
            .arg("ecs-field-doc")
            .arg(&root)
            .arg(field)
            .output()
    };
    let result = execute("process.exit_code")?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let doc: Value = serde_json::from_slice(&result.stdout)?;
    assert_eq!(doc["field"]["path"], "process.exit_code");
    assert_eq!(doc["field"]["annotations"]["example"], 137);
    assert!(
        doc["field"]["description"]
            .as_str()
            .is_some_and(|s| s.contains("should be absent"))
    );
    assert_eq!(
        doc["qualification"],
        "native field documentation; not a justified source mapping"
    );
    let missing = execute("does.not.exist")?;
    assert_eq!(missing.status.code(), Some(2));
    assert!(missing.stdout.is_empty());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("unknown native field"));
    Ok(())
}
