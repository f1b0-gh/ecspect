//! Derive relay mapping rows from the same declaration used by the writer.
use crate::Error;
use serde_json::{Value, json};

pub(crate) struct Branch {
    pub(crate) field: String,
    pub(crate) target: String,
    pub(crate) predicate: Value,
}

pub(crate) fn branches(declaration: &Value) -> Result<Vec<Branch>, Error> {
    let path = declaration["source_owner"]["path"]
        .as_array()
        .ok_or_else(missing)?;
    let [relay] = path.as_slice() else {
        return Err(missing());
    };
    let source = text(relay)?;
    let owner = &declaration["target_owner"];
    let scope = text(&owner["collection"])?;
    let identity = &declaration["identity"];
    let values = &declaration["values"];
    let mut rows = vec![branch(
        source,
        text(&owner["reference"])?,
        "typed_interface_reference",
    )];
    for (field, rule, encoding) in [
        ("uid", &identity["uid"], "exact_text"),
        ("name", &identity["name"], "exact_text"),
        ("ip", &identity["ip"], "canonical_ip"),
        ("hostname", &identity["hostname"], "exact_reported_hostname"),
        ("type", &values["type"], "exact_reported_label"),
        ("type_id", &values["type_id"], "recognized_type_code"),
    ] {
        let value = text(&rule["value"])?;
        let target = if value.starts_with("related.") {
            value.into()
        } else {
            format!("{scope}.{value}")
        };
        let mut row = branch(&format!("{source}.{field}"), &target, encoding);
        row.predicate["binding"] = json!({
            "native_binding":text(&rule["native_binding"])?,
            "source":format!("{scope}.{}", text(&rule["reference"])?),
            "target":target,
        });
        if field == "type_id" {
            row.predicate["values"] = rule["known"].clone();
        }
        if field == "type" {
            row.predicate["when"] = json!("type_code_unresolved_absent_or_label_identical");
        }
        rows.push(row);
    }
    for (field, target, encoding) in [
        ("mac", &identity["mac"]["target"], "exact_reported_mac"),
        (
            "uid_numeric",
            &identity["uid_numeric"]["target"],
            "exact_signed_long",
        ),
        ("namespace", &values["namespace"]["target"], "exact_text"),
        (
            "subnet_prefix",
            &values["subnet_prefix"]["signed_long"],
            "exact_signed_long",
        ),
        (
            "subnet_prefix",
            &values["subnet_prefix"]["exact_decimal"],
            "exact_decimal_outside_signed_long",
        ),
        (
            "type_id",
            &values["type_id"]["unresolved"]["target"],
            "reserved_type_code",
        ),
    ] {
        let mut row = branch(
            &format!("{source}.{field}"),
            &format!("{scope}.{}", text(target)?),
            encoding,
        );
        if field == "uid_numeric" {
            row.predicate["requires"] = identity["uid_numeric"]["requires"].clone();
            row.predicate["target_encoding"] = json!("raw_long");
        }
        if encoding == "reserved_type_code" {
            row.predicate["values"] = values["type_id"]["unresolved"]["values"].clone();
            row.predicate["requires_label_for"] =
                values["type_id"]["unresolved"]["requires_label_for"].clone();
        }
        rows.push(row);
    }
    let mut label = branch(
        &format!("{source}.type"),
        text(&values["type"]["separate_label"])?,
        "exact_reported_label",
    );
    label.predicate["when"] = json!("known_type_code_and_reported_label_differs");
    rows.push(label);
    let ports = &declaration["ports"];
    let collection = format!("{source}.{}", text(&ports["source"])?);
    let target = format!("{scope}.{}", text(&ports["target"])?);
    rows.push(branch(&collection, &target, "ordered_object_array"));
    let fields = &ports["fields"];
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
        let mut row = branch(
            &format!("{collection}[].{field}"),
            &format!("{target}.{}", text(slot)?),
            encoding,
        );
        row.predicate["occurrence"] = json!("same_relay_and_list_index");
        if field == "port" {
            row.predicate["range"] = json!([fields["port"]["minimum"], fields["port"]["maximum"]]);
        }
        rows.push(row);
    }
    match source {
        "relay" => {}
        "tunnel_interface" => {
            for row in &mut rows {
                row.predicate["owner"] = json!("reported_tunnel_interface");
                if row.predicate["occurrence"] == "same_relay_and_list_index" {
                    row.predicate["occurrence"] = json!("same_interface_and_list_index");
                }
            }
        }
        _ => return Err(missing()),
    }
    Ok(rows)
}

fn branch(field: &str, target: &str, encoding: &str) -> Branch {
    Branch {
        field: field.into(),
        target: target.into(),
        predicate: json!({"owner":"reported_dhcp_relay","encoding":encoding}),
    }
}

fn text(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)
}

fn missing() -> Error {
    Error::Invalid("Incomplete DHCP relay correspondence".into())
}

#[cfg(test)]
#[path = "dhcp_relay_correspondences_tests.rs"]
mod tests;
