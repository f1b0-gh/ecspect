use std::process::Command;
#[test]
fn contract_command_refuses_before_reading_source_or_event()
-> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .args([
            "validate-contract",
            "/missing/model.ncl",
            "/missing/event.json",
        ])
        .output()?;
    assert!(!output.status.success());
    let error = String::from_utf8(output.stderr)?;
    assert!(
        error.contains("event validation via Nickel contracts is unavailable"),
        "{error}"
    );
    assert!(output.stdout.is_empty());
    Ok(())
}
