//! Preserve the AS reported by one Proxy relay.
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Map, Value, json};

pub(crate) fn attach(relay: RawNode<'_>, related: &mut Value) -> Result<(), Refusal> {
    let Some(source) = relay.get("autonomous_system") else {
        return Ok(());
    };
    let mut as_fields = Map::new();
    for (member, value) in source.members().ok_or(Refusal::SourceValue)? {
        match member {
            "name" => {
                let name = value.string().ok_or(Refusal::SourceValue)?;
                as_fields.insert("organization".into(), json!({"name":name}));
            }
            "number" => {
                let number = value
                    .number()
                    .filter(|number| number.is_integer())
                    .ok_or(Refusal::SourceValue)?;
                let (field, encoded) = match number.as_i64() {
                    Some(value) => ("number", Value::from(value)),
                    None => {
                        let decimal = number.integer_text(32_766).ok_or(Refusal::OutputLimit)?;
                        ("number_decimal", Value::String(decimal))
                    }
                };
                as_fields.insert(field.into(), encoded);
            }
            _ => return Err(Refusal::Representation),
        }
    }
    if as_fields.is_empty() {
        return Err(Refusal::SourceValue);
    }
    let extensions = related
        .get_mut("ecspect")
        .and_then(Value::as_object_mut)
        .ok_or(Refusal::Association)?;
    if extensions
        .get("proxy")
        .and_then(|proxy| proxy.get("context"))
        .and_then(Value::as_str)
        != Some("proxy_address")
    {
        return Err(Refusal::Association);
    }
    if let Some(existing) = extensions.get("proxy_as") {
        return if existing.as_object() == Some(&as_fields) {
            Ok(())
        } else {
            Err(Refusal::TargetConflict)
        };
    }
    extensions.insert("proxy_as".into(), Value::Object(as_fields));
    Ok(())
}
