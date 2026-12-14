//! Derive both owner rows and leaf branches from the guarded SMB declaration.
use crate::Error;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(crate) struct Branch {
    pub(crate) field: String,
    pub(crate) target: String,
    pub(crate) predicate: Value,
}

pub(crate) fn branches(declaration: &Value) -> Result<Vec<Branch>, Error> {
    let target = text(&declaration["target_path"])?;
    let source = text(&declaration["source_path"][0])?;
    let interface = &declaration["interface"];
    let child_source = format!("{source}.{}", text(&interface["source"])?);
    let child_target = format!("{target}.{}", text(&interface["target"])?);
    let mut rows = Vec::new();
    for (from, to, fields) in [
        (source, target, &declaration["fields"]),
        (
            child_source.as_str(),
            child_target.as_str(),
            &interface["fields"],
        ),
    ] {
        rows.push(branch(from.into(), to.into(), "native_scalar_object"));
        let fields = fields.as_object().ok_or_else(missing)?;
        for (field, rule) in fields {
            let source = format!("{from}.{field}");
            if rule.get("signed_long").is_some() {
                for (key, encoding) in [
                    ("signed_long", "exact_signed_long"),
                    ("exact_decimal", "exact_decimal_outside_signed_long"),
                ] {
                    let target = format!("{to}.{}", text(&rule[key])?);
                    rows.push(branch(source.clone(), target, encoding));
                }
                continue;
            }
            let target = format!("{to}.{}", text(&rule["target"])?);
            let mut row = match rule.get("representation").and_then(Value::as_str) {
                Some("OrderedTextArray") => {
                    let mut row = branch(source, target, "ordered_text_array");
                    row.predicate["source_order"] = json!("preserved");
                    row.predicate["duplicates"] = json!("preserved");
                    row
                }
                Some(_) => return Err(missing()),
                None => branch(source, target, "exact_text"),
            };
            if let Some(lexical) = rule.get("lexical") {
                row.predicate["lexical"] = lexical.clone();
            }
            rows.push(row);
        }
    }
    Ok(rows)
}

pub(crate) fn descriptions(
    declaration: &Value,
    reference: &Value,
) -> Result<BTreeMap<String, String>, Error> {
    branches(declaration)?
        .into_iter()
        .map(|branch| {
            let path = format!("class:smb_activity.{}", branch.field);
            let resolved =
                crate::crosswalk::resolve_source(reference, &path).map_err(Error::Invalid)?;
            let canonical = text(&resolved["canonical"])?;
            let description = canonical
                .split('.')
                .fold(reference, |value, part| &value[part])
                .get("description")
                .ok_or_else(missing)?;
            Ok((branch.field, text(description)?.to_owned()))
        })
        .collect()
}

fn branch(field: String, target: String, encoding: &str) -> Branch {
    Branch {
        field,
        target,
        predicate: json!({"ownership":"same_reported_smb_dce_rpc_occurrence","encoding":encoding}),
    }
}

fn text(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(missing)
}

fn missing() -> Error {
    Error::Invalid("Incomplete SMB DCE/RPC correspondence declaration".into())
}

#[cfg(test)]
#[path = "smb_dce_rpc_correspondences_tests.rs"]
mod tests;
