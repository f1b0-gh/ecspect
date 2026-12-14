use serde_json::{Value, json};
use std::{env, fs, path::PathBuf, process::Command};
#[test]
fn bulk_model_check_recycles_workers_and_refuses_partial_success()
-> Result<(), Box<dyn std::error::Error>> {
    let parent = PathBuf::from(env::var_os("ECSPECT_TEST_RUN").ok_or("test run required")?);
    let root = parent.join(format!("model-batches-{}", std::process::id()));
    fs::create_dir(&root)?;
    for area in ["catalogue", "reference", "correspondences"] {
        fs::create_dir(root.join(area))?;
    }
    let entries: Vec<_> = (0..9)
        .map(|i| format!("{{id=\"events/e{i}\",kind=\"event\",module=\"e{i}.ncl\"}}"))
        .collect();
    fs::write(
        root.join("catalogue/manifest.ncl"),
        format!(
            "{{format_version=1,ecs_version=\"9.5.0\",entries=[{}]}}",
            entries.join(",")
        ),
    )?;
    for i in 0..9 {
        fs::write(
            root.join(format!("catalogue/e{i}.ncl")),
            "{class=\"example\",domain=\"test\",schema={format_version=1}}",
        )?;
    }
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_ecspect"))
            .arg("catalogue-model-check")
            .arg(&root)
            .output()
    };
    let output = run()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(report["decoded"], 9);
    assert_eq!(report["worker_batches"], 2);
    assert_eq!(report["max_definitions_per_worker"], 8);
    assert_eq!(report["semantic_admission"], false);
    fs::write(
        root.join("catalogue/e8.ncl"),
        "{class=\"example\",domain=\"test\",schema={format_version=1,unknown_rule=true}}",
    )?;
    let output = run()?;
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("events/e8"));
    let output = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("catalogue-model-batch")
        .arg(&root)
        .args((0..9).map(|i| format!("events/e{i}")))
        .output()?;
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("1..8"));
    let output = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("catalogue-model-batch")
        .arg(&root)
        .args(["events/e0", "events/e0"])
        .output()?;
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("duplicate"));
    assert_eq!(report["unsupported"], json!([]));
    fs::remove_dir_all(root)?;
    Ok(())
}
