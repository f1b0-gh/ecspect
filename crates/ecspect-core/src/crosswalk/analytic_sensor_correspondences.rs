//! Export the reported sensor observations from the same declaration as the writer.
use crate::Error;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(crate) struct Branch {
    pub(crate) field: String,
    pub(crate) target: String,
    pub(crate) predicate: Value,
}

pub(crate) fn branches(declaration: &Value) -> Result<Vec<Branch>, Error> {
    let path = declaration["source_path"].as_array().ok_or_else(missing)?;
    let [analytic, sensors] = path.as_slice() else {
        return Err(missing());
    };
    let source = format!("{}.{}", text(analytic)?, text(sensors)?);
    let member = |leaf: &str| format!("{source}[].{leaf}");
    let owner = &declaration["owner"];
    let pool = text(&owner["collection"])?;
    let reported = &declaration["reported"];
    let layer = &reported["layers"];
    let layer_id = member(text(&layer["source"])?);
    let mut rows = vec![
        branch(
            source.clone(),
            format!(
                "{}.{}",
                text(&owner["root"])?,
                text(&owner["sensor_field"])?
            ),
            json!({"encoding":"ordered_sensor_references", "pool":pool, "duplicates":"preserved",
                   "source_order":"preserved", "empty":"explicit_empty_references"}),
        ),
        branch(
            layer_id.clone(),
            format!("{pool}.{}", text(&layer["slots"]["known"])?),
            json!({"encoding":"known_sensor_layer","mapping":layer["known"]}),
        ),
        branch(
            layer_id,
            format!("{pool}.{}", text(&layer["slots"]["reserved"])?),
            json!({"encoding":"reserved_sensor_layer","codes":layer["reserved"],"require_label_for":layer["require_label"]}),
        ),
        branch(
            member(text(&layer["label"])?),
            format!("{pool}.{}", text(&layer["slots"]["label"])?),
            json!({"encoding":"exact_reported_text","role":"reported_layer_label"}),
        ),
    ];
    for field in ["name", "uid"] {
        rows.push(branch(
            member(field),
            format!("{pool}.{}", text(&reported["text"][field])?),
            json!({"encoding":"exact_reported_text","role":"reported_sensor_identity"}),
        ));
    }
    if reported["require_uid_for_numeric"] != true {
        return Err(missing());
    }
    rows.push(branch(
        member("uid_numeric"),
        format!("{pool}.{}", text(&reported["long"]["uid_numeric"])?),
        json!({"encoding":"exact_signed_long","requires":reported["text"]["uid"]}),
    ));
    Ok(rows)
}

pub(crate) fn descriptions(
    declaration: &Value,
    reference: &Value,
) -> Result<BTreeMap<String, String>, Error> {
    branches(declaration)?
        .into_iter()
        .map(|branch| {
            let selection = format!("class:security_finding.{}", branch.field);
            let resolved =
                crate::crosswalk::resolve_source(reference, &selection).map_err(Error::Invalid)?;
            let path = text(&resolved["canonical"])?;
            let attribute = path.split('.').fold(reference, |value, part| &value[part]);
            Ok((branch.field, text(&attribute["description"])?.to_owned()))
        })
        .collect()
}

fn branch(field: String, target: String, mut predicate: Value) -> Branch {
    predicate["ownership"] = json!("same_analytic_and_sensor_index");
    Branch {
        field,
        target,
        predicate,
    }
}

fn text(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(missing)
}

fn missing() -> Error {
    Error::Invalid("Incomplete analytic sensor correspondence declaration".into())
}

#[cfg(test)]
#[path = "analytic_sensor_correspondences_tests.rs"]
mod tests;
