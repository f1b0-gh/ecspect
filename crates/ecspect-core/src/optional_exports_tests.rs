use crate::{Error, optional_exports};
use nickel_lang::Context;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

fn source(text: &str) -> Result<PathBuf, Error> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let root = env::var_os("ECSPECT_TEST_RUN")
        .ok_or_else(|| Error::Invalid("test run required".into()))?;
    let path = PathBuf::from(root).join(format!(
        "yaml-{}-{}.ncl",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?
        .write_all(text.as_bytes())?;
    Ok(path)
}

fn decoded(yaml: &str) -> Result<Value, Error> {
    let mut context = Context::new();
    let literal = serde_json::to_string(yaml)?.replace("%{", "\\%{");
    let expression = context
        .eval_deep_for_export(&format!("std.deserialize 'Yaml {literal}"))
        .map_err(crate::diagnostic)?;
    Ok(serde_json::from_str(
        &context
            .expr_to_json(&expression)
            .map_err(crate::diagnostic)?,
    )?)
}

#[test]
fn yaml_preserves_supported_numbers_and_export_visibility() -> Result<(), Error> {
    let path = source(
        "{ minimum = -9223372036854775808, maximum = 18446744073709551615, large = 9007199254740993, decimal = -0.1, rational = 1 / 8, nested = [{ value | Number = 0.3 }], hidden | not_exported = 1 / 3, absent | optional | Number }",
    )?;
    let output = optional_exports::yaml(&path, None)?;
    assert!(
        output.contains("minimum:"),
        "expected readable YAML mapping"
    );
    assert_eq!(
        decoded(&output)?,
        json!({"minimum":i64::MIN,"maximum":u64::MAX,"large":9007199254740993_u64,
            "decimal":-0.1,"rational":0.125,"nested":[{"value":0.3}]})
    );
    fs::remove_file(path)?;
    Ok(())
}

#[test]
fn yaml_keeps_strings_literal_including_interpolation_and_document_markers() -> Result<(), Error> {
    let path = source(
        r##"{ values = ["null", "true", "yes", "00123", "2026-11-23", "---", "...", "!!str", "&anchor", "*alias", "a: b", "#comment", "\%{1 + 1}", "\%{import \"missing.ncl\"}", "Été\n行", "\x00\t\x08\x0c"], "\%{2 + 2}" = "kept" }"##,
    )?;
    assert_eq!(
        decoded(&optional_exports::yaml(&path, None)?)?,
        json!({"values":["null","true","yes","00123","2026-11-23","---","...",
            "!!str","&anchor","*alias","a: b","#comment","%{1 + 1}",
            "%{import \"missing.ncl\"}","Été\n行","\0\t\u{8}\u{c}"],"%{2 + 2}":"kept"})
    );
    fs::remove_file(path)?;
    Ok(())
}

#[test]
fn yaml_preserves_empty_containers_null_and_array_order() -> Result<(), Error> {
    for (text, expected) in [
        ("{}", json!({})),
        ("[]", json!([])),
        ("null", Value::Null),
        (
            "[{}, [], null, true, false, [3, 2, 1]]",
            json!([{}, [], null, true, false, [3, 2, 1]]),
        ),
    ] {
        let path = source(text)?;
        assert_eq!(decoded(&optional_exports::yaml(&path, None)?)?, expected);
        fs::remove_file(path)?;
    }
    Ok(())
}

#[test]
fn yaml_reuses_import_and_member_rules_without_exporting_siblings() -> Result<(), Error> {
    let dependency = source("{ value = 42 }")?;
    let name = dependency
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| Error::Invalid("fixture path".into()))?;
    let path = source(&format!(
        "{{ chosen = import \"{name}\", sibling = false }}"
    ))?;
    assert_eq!(
        decoded(&optional_exports::yaml(&path, Some("chosen"))?)?,
        json!({"value":42})
    );
    for member in ["", "chosen..value", "chosen; null", "absent"] {
        assert!(optional_exports::yaml(&path, Some(member)).is_err());
    }
    fs::remove_file(path)?;
    fs::remove_file(dependency)?;
    Ok(())
}

#[test]
fn yaml_refuses_lossy_numbers_and_invalid_definitions() -> Result<(), Error> {
    for text in [
        "1 / 3",
        "9007199254740993.1",
        "18446744073709551617",
        "-9223372036854775809",
        "{ nested = [1.0000000000000001] }",
    ] {
        let path = source(text)?;
        let result = optional_exports::yaml(&path, None);
        assert!(
            matches!(result, Err(Error::Invalid(ref message)) if message.contains("numeric precision")),
            "{text}: {result:?}"
        );
        fs::remove_file(path)?;
    }
    for text in [
        "{ value | Number = true }",
        "fun x => x",
        "import \"missing.ncl\"",
    ] {
        let path = source(text)?;
        assert!(optional_exports::yaml(&path, None).is_err());
        fs::remove_file(path)?;
    }
    Ok(())
}
