//! Optional derived catalogue serialization; never a validation entry point.
use crate::Error;
use nickel_lang::{Context, Expr};
use serde_json::Value;
use std::path::Path;

/// Export a trusted Nickel definition as YAML, preserving evaluated values.
/// Hidden/absent fields follow the existing evaluator's export visibility.
/// YAML is a generated output, never a catalogue authority or event validator.
/// # Errors
/// Preserves source evaluation/precision failures and refuses any YAML roundtrip
/// that changes values or types. No partial text is returned on error.
pub fn yaml(path: &Path, member: Option<&str>) -> Result<String, Error> {
    let expected = crate::evaluate(path, member)?;
    let mut context = Context::new();
    let expression = deserialize(&mut context, "Json", &serde_json::to_string(&expected)?)?;
    let output = context
        .expr_to_yaml(&expression)
        .map_err(crate::diagnostic)?;
    let roundtrip = deserialize(&mut context, "Yaml", &output)?;
    let actual: Value = serde_json::from_str(
        &context
            .expr_to_json(&roundtrip)
            .map_err(crate::diagnostic)?,
    )?;
    if actual != expected {
        return Err(Error::Invalid(format!(
            "{}: YAML export cannot preserve the evaluated definition exactly",
            path.display()
        )));
    }
    Ok(output)
}

fn deserialize(context: &mut Context, format: &str, text: &str) -> Result<Expr, Error> {
    // JSON quoting alone would leave Nickel's interpolation marker executable.
    // These strings carry generated data; they must never become Nickel code.
    let literal = serde_json::to_string(text)?.replace("%{", "\\%{");
    context
        .eval_deep_for_export(&format!("std.deserialize '{format} {literal}"))
        .map_err(crate::diagnostic)
}

#[cfg(test)]
#[path = "optional_exports_tests.rs"]
mod tests;
