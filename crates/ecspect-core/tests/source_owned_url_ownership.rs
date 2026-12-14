#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, SourceOwnedGroup},
};
use serde_json::{Value, json};
fn declaration() -> Result<Value, Error> {
    Ok(serde_json::from_str(include_str!(
        "../../../fixtures/conversion/attack-export/declaration.json"
    ))?)
}
fn nickel(value: &Value) -> String {
    match value {
        Value::Object(fields) => format!(
            "{{{}}}",
            fields
                .iter()
                .map(|(key, value)| format!("{}={}", Value::String(key.clone()), nickel(value)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(nickel).collect::<Vec<_>>().join(",")
        ),
        other => other.to_string(),
    }
}
#[test]
fn written_url_role_belongs_to_declared_owned_targets() -> Result<(), Error> {
    let group: SourceOwnedGroup =
        serde_json::from_value(declaration()?["source_owned_groups"][0].clone())?;
    let targets = group.owned_paths();
    for actual_write in ["url.original", "url.ecspect.context.role"] {
        assert!(
            targets
                .iter()
                .any(|p| actual_write == p || actual_write.starts_with(&format!("{p}."))),
            "unclaimed write {actual_write}: {targets:?}"
        );
    }
    Ok(())
}
#[test]
fn url_sibling_writers_and_guards_are_refused_as_overlaps() -> Result<(), Error> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let base = declaration()?;
    let mut writer = base.clone();
    writer["rules"] = json!([{"operation":"identity_string","source_field":"message","target_path":"url.ecspect.context.role","meaning":"A competing writer must not claim an implicitly constructed URL member."}]);
    let mut guard = base;
    guard["routes"][0]["context"] = json!([{"predicate":"text_equals","path":"url.ecspect.context.role","value":"observed_original_url"}]);
    for (input, reason) in [
        (writer, "reference value target overlaps another writer"),
        (guard, "guarded fields must come from independent context"),
    ] {
        match ConversionPlan::compile(&catalogue, nickel(&input).as_bytes()) {
            Err(error) => assert!(
                error.to_string().contains(reason),
                "expected ownership refusal {reason}: {error}"
            ),
            Ok(_) => return Err(Error::Invalid("competing URL ownership admitted".into())),
        }
    }
    Ok(())
}
