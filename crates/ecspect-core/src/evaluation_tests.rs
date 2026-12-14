use super::{Error, evaluate_expression};
use serde_json::json;

#[test]
fn nickel_export_refuses_lossy_numbers_before_exposing_a_definition() {
    for source in [
        "9007199254740993.1",
        "18446744073709551617",
        "-9223372036854775809",
        "1.0000000000000001",
        "1 / 3",
        "{ nested = [{ bound = 9007199254740993.1 }] }",
    ]
    .into_iter()
    .map(str::to_owned)
    .chain([
        format!("0.{}1", "0".repeat(399)),
        format!("-0.{}1", "0".repeat(399)),
    ]) {
        let result = evaluate_expression(&source);
        assert!(
            matches!(result, Err(Error::Invalid(ref message)) if message.contains("numeric precision")),
            "{source}: {result:?}"
        );
    }
}

#[test]
fn nickel_export_preserves_exact_supported_numbers_and_export_visibility() -> Result<(), Error> {
    let value = evaluate_expression(
        "{ minimum = -9223372036854775808, maximum = 18446744073709551615, large = 9007199254740993, decimal = -0.1, rational = 1 / 8, nested = [{ value | Number = 0.3 }], hidden | not_exported = 1 / 3, absent | optional | Number }",
    )?;
    assert_eq!(
        value,
        json!({"minimum":i64::MIN,"maximum":u64::MAX,"large":9007199254740993_u64,"decimal":-0.1,"rational":0.125,"nested":[{"value":0.3}]})
    );
    Ok(())
}

#[test]
fn evaluation_session_reuses_imports_only_within_its_bounded_batch() -> Result<(), Error> {
    use super::evaluation::EvaluationSession;
    use std::{env, fs, io::Write, path::PathBuf};
    let run = PathBuf::from(
        env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("test run required".into()))?,
    );
    let path = run.join(format!("session-import-{}.ncl", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(b"{ value = 1 }")?;
    drop(file);
    let modified = fs::metadata(&path)?.modified()?;
    let restore_modified = || -> Result<(), Error> {
        fs::OpenOptions::new()
            .write(true)
            .open(&path)?
            .set_times(fs::FileTimes::new().set_modified(modified))?;
        Ok(())
    };
    let import = super::import(&path, "ncl")?;
    let mut session = EvaluationSession::default();
    for n in 0..8 {
        let value = session.evaluate(&format!("{{ imported = ({import}).value, own = {n} }}"))?;
        assert_eq!(value, json!({"imported":1,"own":n}));
        fs::write(&path, "{ value = 2 }")?;
        restore_modified()?;
    }
    assert_eq!(session.evaluate(&format!("({import}).value"))?, json!(2));
    let mut fresh = EvaluationSession::default();
    fs::write(&path, "{ value = 3 }")?;
    restore_modified()?;
    assert_eq!(fresh.evaluate(&format!("({import}).value"))?, json!(3));
    assert!(session.evaluate("1 / 3").is_err());
    assert_eq!(
        session.evaluate(&format!("({import}).value"))?,
        json!(3),
        "failed sessions must discard cached imports"
    );
    fs::remove_file(path)?;
    Ok(())
}

#[test]
fn evaluation_session_preserves_numeric_and_export_boundaries() -> Result<(), Error> {
    use super::evaluation::EvaluationSession;
    let mut session = EvaluationSession::default();
    for source in ["1 / 3", "9007199254740993.1", "18446744073709551617"] {
        assert!(
            matches!(session.evaluate(source), Err(Error::Invalid(ref message)) if message.contains("numeric precision"))
        );
    }
    assert_eq!(
        session.evaluate(
            "{ value = 9007199254740993, hidden | not_exported = 1 / 3, lazy | optional | Number }"
        )?,
        json!({"value":9007199254740993_u64})
    );
    assert!(
        session
            .evaluate("std.fail_with \"session failure\"")
            .is_err()
    );
    assert_eq!(session.evaluate("42")?, json!(42));
    Ok(())
}
