use serde_json::Value;
use std::{env, fs, path::PathBuf, process::Command};
#[test]
fn complete_static_report_separates_findings_from_technical_failures()
-> Result<(), Box<dyn std::error::Error>> {
    let run = PathBuf::from(env::var_os("ECSPECT_TEST_RUN").ok_or("test run required")?);
    let root = run.join(format!("compatibility-{}", std::process::id()));
    fs::create_dir(&root)?;
    for area in ["catalogue", "reference/ecs", "correspondences"] {
        fs::create_dir_all(root.join(area))?;
    }
    let core = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ecspect-core");
    fs::copy(
        core.join("reference/ecs/9.5.0.ncl"),
        root.join("reference/ecs/9.5.0.ncl"),
    )?;
    fs::copy(
        core.join("reference/compatibility-policy.ncl"),
        root.join("reference/compatibility-policy.ncl"),
    )?;
    let mut entries: Vec<_> = (0..9)
        .map(|i| {
            format!(
                "{{id=\"objects/extensions/o{i}\",kind=\"extension_object\",module=\"o{i}.ncl\"}}"
            )
        })
        .collect();
    entries.push("{id=\"records/r\",kind=\"record\",module=\"r.ncl\"}".into());
    fs::write(
        root.join("catalogue/manifest.ncl"),
        format!(
            "{{format_version=1,ecs_version=\"9.5.0\",entries=[{}]}}",
            entries.join(",")
        ),
    )?;
    fs::write(
        root.join("catalogue/r.ncl"),
        "{record=\"r\",schema={format_version=1}}",
    )?;
    let object = |i: usize, path: &str, kind: &str| {
        format!(
            "{{name=\"o{i}\",instantiated_as=\"o{i}\",roles=[\"target\"],fields=[{{path=\"{path}\",type=\"{kind}\"}}]}}"
        )
    };
    for i in 0..9 {
        fs::write(
            root.join(format!("catalogue/o{i}.ncl")),
            object(i, &format!("dns.ecspect.o{i}.flag"), "boolean"),
        )?;
    }
    let execute = || {
        Command::new(env!("CARGO_BIN_EXE_ecspect"))
            .arg("catalogue-ecs-check")
            .arg(&root)
            .output()
    };
    let result = execute()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: Value = serde_json::from_slice(&result.stdout)?;
    assert_eq!(report["checked_definitions"], 9);
    assert_eq!(report["worker_batches"], 2);
    assert_eq!(report["checks_passed"], true);
    assert_eq!(report["full_catalogue_validation"], false);
    assert_eq!(report["unvalidated"][0]["id"], "records/r");
    // Parent and child deliberately fall into different worker batches.
    let child = |parents: &str| {
        object(8, "dns.ecspect.o0.o8.flag", "boolean").replacen(
            '{',
            &format!("{{within=[{parents}],"),
            1,
        )
    };
    fs::write(root.join("catalogue/o8.ncl"), child("\"o0\""))?;
    assert!(execute()?.status.success());
    for parents in ["\"missing\"", "\"o8\"", "\"o0\",\"o0\"", "\"o0\",\"o1\""] {
        fs::write(root.join("catalogue/o8.ncl"), child(parents))?;
        let result = execute()?;
        assert_eq!(result.status.code(), Some(1), "accepted within=[{parents}]");
        let report: Value = serde_json::from_slice(&result.stdout)?;
        assert!(report["findings"].as_array().is_some_and(|rows| {
            rows.iter().any(|r| {
                r["code"] == "I5"
                    && r["subject"] == "o8"
                    && r["definition"] == "objects/extensions/o8"
            })
        }));
    }
    fs::write(root.join("catalogue/o8.ncl"), child("\"o0\""))?;
    fs::write(
        root.join("catalogue/o0.ncl"),
        object(0, "ecspect.actor.o0.flag", "boolean").replace("target", "actor"),
    )?;
    assert_eq!(execute()?.status.code(), Some(1), "accepted actor parent");
    fs::write(
        root.join("catalogue/o0.ncl"),
        object(0, "dns.ecspect.o0.flag", "boolean"),
    )?;
    fs::write(
        root.join("catalogue/o1.ncl"),
        object(1, "dns.ecspect.o0.o1.flag", "boolean").replacen('{', "{within=[\"o0\"],", 1),
    )?;
    fs::write(
        root.join("catalogue/o8.ncl"),
        child("\"o0\",\"o1\"").replace("dns.ecspect.o0.o8.flag", "dns.ecspect.o0.o1.o8.flag"),
    )?;
    assert!(execute()?.status.success(), "valid ancestor chain refused");
    fs::write(root.join("catalogue/o8.ncl"), child("\"o1\""))?;
    assert_eq!(
        execute()?.status.code(),
        Some(1),
        "accepted incomplete ancestor chain"
    );
    fs::write(
        root.join("catalogue/o1.ncl"),
        object(1, "dns.ecspect.o1.flag", "boolean"),
    )?;
    for extra in [
        "state_graph=true,",
        "ecs_fields={target=[\"user.id\"]},",
        "identity_fields={target=\"user.id\"},",
    ] {
        fs::write(
            root.join("catalogue/o8.ncl"),
            child("\"o0\"").replacen('{', &format!("{{{extra}"), 1),
        )?;
        let result = execute()?;
        assert_eq!(result.status.code(), Some(1));
        let report: Value = serde_json::from_slice(&result.stdout)?;
        assert!(
            report["findings"].as_array().is_some_and(|rows| rows
                .iter()
                .any(|r| r["code"] == "I5" && r["definition"] == "objects/extensions/o8")),
            "nested native identity accepted: {extra}"
        );
    }
    fs::write(root.join("catalogue/o8.ncl"), child("\"o0\""))?;
    fs::write(
        root.join("catalogue/o1.ncl"),
        object(1, "dns.ecspect.o1.flag", "boolean").replace("name=\"o1\"", "name=\"o0\""),
    )?;
    let result = execute()?;
    let report: Value = serde_json::from_slice(&result.stdout)?;
    assert!(
        report["findings"].as_array().is_some_and(|rows| rows
            .iter()
            .any(|r| r["code"] == "I5" && r["definition"] == "objects/extensions/o8")),
        "ambiguous parent accepted"
    );
    fs::write(
        root.join("catalogue/o1.ncl"),
        object(1, "dns.ecspect.o1.flag", "boolean"),
    )?;
    fs::write(
        root.join("catalogue/o8.ncl"),
        object(8, "dns.ecspect.o8.flag", "boolean"),
    )?;
    fs::write(
        root.join("catalogue/o8.ncl"),
        object(8, "dns.ecspect.o8.question", "keyword"),
    )?;
    let result = execute()?;
    assert_eq!(
        result.status.code(),
        Some(1),
        "native DNS container copy accepted"
    );
    let report: Value = serde_json::from_slice(&result.stdout)?;
    assert!(report["findings"].as_array().is_some_and(|rows| {
        rows.iter()
            .any(|r| r["code"] == "I2" && r["subject"] == "dns.ecspect.o8.question")
    }));
    fs::write(
        root.join("catalogue/o8.ncl"),
        object(8, "dns.ecspect.o8.flag", "boolean"),
    )?;
    let duplicate_name =
        object(8, "dns.ecspect.o8.flag", "boolean").replace("name=\"o8\"", "name=\"o0\"");
    fs::write(root.join("catalogue/o8.ncl"), duplicate_name)?;
    let result = execute()?;
    assert_eq!(result.status.code(), Some(1));
    let duplicate_report: Value = serde_json::from_slice(&result.stdout)?;
    assert!(duplicate_report["findings"].as_array().is_some_and(|rows| {
        rows.iter()
            .any(|r| r["code"] == "O1" && r["subject"] == "o0")
    }));
    fs::write(
        root.join("catalogue/o8.ncl"),
        object(8, "dns.ecspect.o0.flag", "boolean"),
    )?;
    let result = execute()?;
    assert_eq!(result.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&result.stdout)?;
    assert_eq!(report["checks_passed"], false);
    assert!(report["findings"].as_array().is_some_and(|rows| {
        rows.iter()
            .any(|r| r["code"] == "O1" && r["definition"] == "objects/extensions/o8")
    }));
    fs::write(
        root.join("catalogue/o8.ncl"),
        object(8, "dns.ecspect.o0.flag.child", "keyword"),
    )?;
    let result = execute()?;
    assert_eq!(result.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&result.stdout)?;
    assert!(report["findings"].as_array().is_some_and(|rows| {
        rows.iter()
            .any(|r| r["code"] == "I2" && r["subject"] == "dns.ecspect.o0.flag.child")
    }));
    fs::write(root.join("catalogue/o8.ncl"), "{unknown_rule=true}")?;
    let result = execute()?;
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    fs::write(
        root.join("reference/compatibility-policy.ncl"),
        "{format_version=99}",
    )?;
    let result = execute()?;
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("policy differs"));
    fs::remove_dir_all(root)?;
    Ok(())
}
