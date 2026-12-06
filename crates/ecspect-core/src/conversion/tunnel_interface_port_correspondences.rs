//! Derive Tunnel port mapping rows from the same slots as the Rust transaction.
use crate::Error;
use serde_json::{Value, json};

pub(crate) struct Branch {
    pub(crate) field: String,
    pub(crate) target: String,
    pub(crate) predicate: Value,
}

pub(crate) fn branches(declaration: &Value) -> Result<Vec<Branch>, Error> {
    let owner = &declaration["target_owner"];
    let reference = &owner["via_reference"];
    let scope = text(&reference["collection"])?;
    let descend = reference["descend"].as_array().ok_or_else(missing)?;
    let linked = std::iter::once(Ok(scope))
        .chain(descend.iter().map(text))
        .collect::<Result<Vec<_>, _>>()?
        .join(".");
    let path = declaration["source_owner"]["path"]
        .as_array()
        .ok_or_else(missing)?;
    let collection = &declaration["collection"];
    let member = text(&collection["source"])?;
    let source = path
        .iter()
        .map(text)
        .chain(std::iter::once(Ok(member)))
        .collect::<Result<Vec<_>, _>>()?
        .join(".");
    let fields = &collection["fields"];
    let mut rows = Vec::new();
    for (role, prefix) in [
        ("inline", text(&owner["inline"])?),
        ("typed_reference", &linked),
    ] {
        let target = format!("{prefix}.{member}");
        let predicate = |encoding: &str| {
            json!({
                "owner":role,
                "occurrence":"same_reported_interface_and_list_index",
                "source_order":"preserved",
                "duplicates":"preserved",
                "encoding":encoding,
            })
        };
        rows.push(Branch {
            field: source.clone(),
            target: target.clone(),
            predicate: predicate("ordered_object_array"),
        });
        for (field, slot, encoding) in [
            ("port", &fields["port"]["target"], "required_unsigned_port"),
            (
                "protocol_name",
                &fields["protocol_name"]["target"],
                "reported_name",
            ),
            (
                "protocol_num",
                &fields["protocol_num"]["signed_long"],
                "exact_signed_long",
            ),
            (
                "protocol_num",
                &fields["protocol_num"]["exact_decimal"],
                "exact_decimal_outside_signed_long",
            ),
        ] {
            let mut condition = predicate(encoding);
            if field == "port" {
                condition["range"] = json!([fields["port"]["minimum"], fields["port"]["maximum"]]);
            }
            rows.push(Branch {
                field: format!("{source}[].{field}"),
                target: format!("{target}.{}", text(slot)?),
                predicate: condition,
            });
        }
    }
    Ok(rows)
}

fn text(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)
}

fn missing() -> Error {
    Error::Invalid("Incomplete Tunnel interface port correspondence".into())
}

#[cfg(test)]
#[path = "tunnel_interface_port_correspondences_tests.rs"]
mod tests;
