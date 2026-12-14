//! Project a reported User into the exact Proxy relay that supplied it.
use crate::{
    conversion::{ProxyDirectoryFields, Refusal},
    raw_document::{RawDocument, RawNode},
};
use serde_json::{Map, Value, json};

const OBSERVATIONS: &str = "/event/ecspect/user_source_observation";
const IDENTIFIERS: &[(&str, &str)] = &[
    ("uid", "uid_ref"),
    ("name", "name_ref"),
    ("uid_alt", "alternate_uid_ref"),
    ("uid_numeric", "numeric_uid_ref"),
    ("full_name", "full_name_ref"),
    ("display_name", "display_name_ref"),
    ("email_addr", "email_ref"),
];

fn text(node: RawNode<'_>) -> Result<Value, Refusal> {
    Ok(json!(node.string().ok_or(Refusal::SourceValue)?))
}

fn boolean(node: RawNode<'_>) -> Result<Value, Refusal> {
    Ok(json!(node.boolean().ok_or(Refusal::SourceValue)?))
}

fn long(node: RawNode<'_>) -> Result<i64, Refusal> {
    node.number()
        .and_then(|value| value.as_i64())
        .ok_or(Refusal::SourceValue)
}

fn texts(node: RawNode<'_>) -> Result<Value, Refusal> {
    let list = node.items().ok_or(Refusal::SourceValue)?;
    if list.len() > 4096 {
        return Err(Refusal::OutputLimit);
    }
    Ok(Value::Array(list.map(text).collect::<Result<_, _>>()?))
}

fn tags(node: RawNode<'_>) -> Result<Value, Refusal> {
    let list = node.items().ok_or(Refusal::SourceValue)?;
    if list.len() > 4096 {
        return Err(Refusal::OutputLimit);
    }
    let records = list.map(|item| {
        let mut tag = Map::new();
        for (member, value) in item.members().ok_or(Refusal::SourceValue)? {
            let (field, value) = match member {
                "name" => ("key", text(value)?),
                "value" => ("value", text(value)?),
                "values" => ("values", texts(value)?),
                _ => return Err(Refusal::Representation),
            };
            tag.insert(field.into(), value);
        }
        if !tag.contains_key("key") || !tag.contains_key("value") && !tag.contains_key("values") {
            return Err(Refusal::SourceValue);
        }
        Ok(Value::Object(tag))
    });
    Ok(Value::Array(records.collect::<Result<_, _>>()?))
}

fn account(node: RawNode<'_>) -> Result<Value, Refusal> {
    let mut account = Map::new();
    for (member, value) in node.members().ok_or(Refusal::SourceValue)? {
        let (field, value) = match member {
            "uid" | "name" => (member, text(value)?),
            "uid_numeric" => ("numeric_uid", json!(long(value)?)),
            "type_id" => ("type_code", json!(long(value)?)),
            "type" => ("type_label", text(value)?),
            "is_disabled" => ("disabled", boolean(value)?),
            "is_locked" => ("locked", boolean(value)?),
            "is_on_premises_sync_enabled" => ("on_premises_sync_enabled", boolean(value)?),
            "labels" => ("labels", texts(value)?),
            "tags" => ("tags", tags(value)?),
            _ => return Err(Refusal::Representation),
        };
        account.insert(field.into(), value);
    }
    if !account.contains_key("uid")
        && (!account.contains_key("name") || account.contains_key("numeric_uid"))
    {
        return Err(Refusal::SourceValue);
    }
    account.insert("identity_layout".into(), json!("reported"));
    Ok(Value::Object(account))
}

fn integer_score(node: RawNode<'_>) -> Result<(&'static str, Value), Refusal> {
    let value = node
        .number()
        .filter(|number| number.is_integer())
        .ok_or(Refusal::SourceValue)?;
    if let Some(value) = value.as_i64() {
        return Ok(("score_as_reported", json!(value)));
    }
    let canonical = value.canonical_token();
    let (digits, scale) = canonical.split_once('e').ok_or(Refusal::Representation)?;
    let zeros = scale.parse::<usize>().map_err(|_| Refusal::OutputLimit)?;
    if digits.len().saturating_add(zeros) > 32_766 {
        return Err(Refusal::OutputLimit);
    }
    let mut decimal = String::from(digits);
    decimal.extend(std::iter::repeat_n('0', zeros));
    Ok(("score_as_reported_decimal", json!(decimal)))
}

fn write_user(
    owner: RawNode<'_>,
    relay_pointer: &str,
    identifiers: &mut Vec<Value>,
    groups_prepared: bool,
    organization_prepared: bool,
    credentials_prepared: bool,
    directory_prepared: bool,
) -> Result<Value, Refusal> {
    if !["uid", "name", "account"]
        .into_iter()
        .any(|key| owner.get(key).is_some())
        || owner.get("uid_numeric").is_some() && owner.get("uid").is_none()
    {
        return Err(Refusal::SourceValue);
    }

    let mut user = Map::from_iter([("binding".into(), json!("observed_identifiers"))]);
    for (member, value) in owner.members().ok_or(Refusal::SourceValue)? {
        let (field, value) = match member {
            "groups" if groups_prepared => continue,
            "org" if organization_prepared => continue,
            "credential_uid" | "programmatic_credentials" if credentials_prepared => continue,
            "ldap_person" if directory_prepared => continue,
            "account" => ("account", account(value)?),
            "domain" => ("domain", text(value)?),
            "forward_addr" => ("forward_address", text(value)?),
            "phone_number" => ("phone_number", text(value)?),
            "has_mfa" => ("mfa_device_assigned", boolean(value)?),
            "risk_level" => ("risk_label", text(value)?),
            "risk_level_id" => ("risk_code", json!(long(value)?)),
            "risk_score" => integer_score(value)?,
            "type" => ("type_label", text(value)?),
            "type_id" => ("type_code", json!(long(value)?)),
            _ => {
                let (_, reference) = IDENTIFIERS
                    .iter()
                    .find(|(source, _)| *source == member)
                    .ok_or(Refusal::Representation)?;
                let token = if member == "uid_numeric" {
                    json!(long(value)?.to_string())
                } else {
                    text(value)?
                };
                let index = if let Some(index) = identifiers.iter().position(|old| *old == token) {
                    index
                } else {
                    if identifiers.len() >= 4096 {
                        return Err(Refusal::OutputLimit);
                    }
                    identifiers.push(token);
                    identifiers.len() - 1
                };
                (*reference, json!(format!("{relay_pointer}/user/{index}")))
            }
        };
        user.insert(field.into(), value);
    }
    Ok(Value::Object(user))
}

/// Reuse the direct User and exact LDAP codecs for each manager occurrence.
pub(super) fn render_manager_user(
    owner: RawNode<'_>,
    context: &RawDocument<'_>,
    directory: &ProxyDirectoryFields,
    pointers: (&str, &str, &str),
    identifiers: &mut Vec<Value>,
    attachments: bool,
    organizations: bool,
) -> Result<String, Refusal> {
    let (source_pointer, owner_pointer, relay_pointer) = pointers;
    let user = write_user(
        owner,
        relay_pointer,
        identifiers,
        attachments,
        organizations,
        attachments,
        true,
    )?;
    let Some(ldap) = owner.get("ldap_person") else {
        return serde_json::to_string(&json!({"user": user})).map_err(|_| Refusal::Representation);
    };
    let Value::Object(user) = user else {
        return Err(Refusal::Representation);
    };
    directory.render_for_manager(
        ldap,
        context,
        (&format!("{source_pointer}/ldap_person"), owner_pointer),
        relay_pointer,
        user,
        identifiers,
    )
}

pub(super) fn append_to_relay(
    mut candidate: Value,
    relay: RawNode<'_>,
    relay_index: usize,
    groups_prepared: bool,
    organization_prepared: bool,
    credentials_prepared: bool,
    directory_prepared: bool,
) -> Result<Value, Refusal> {
    let Some(owner) = relay.get("owner") else {
        return Ok(candidate);
    };
    let relay_pointer = format!("/related/{relay_index}");
    let target = candidate
        .pointer_mut(&relay_pointer)
        .and_then(Value::as_object_mut)
        .ok_or(Refusal::Association)?;
    let proxy = target
        .get("ecspect")
        .and_then(Value::as_object)
        .and_then(|ecspect| ecspect.get("proxy"))
        .and_then(Value::as_object)
        .ok_or(Refusal::Association)?;
    if proxy.get("context").and_then(Value::as_str) != Some("proxy_address")
        || proxy.contains_key("owner_user_ref")
    {
        return Err(Refusal::TargetConflict);
    }
    let mut identifiers = match target.get("user") {
        None => Vec::new(),
        Some(Value::Array(values)) if values.iter().all(Value::is_string) => values.clone(),
        Some(_) => return Err(Refusal::ContextShape),
    };
    if identifiers.len() > 4096 {
        return Err(Refusal::OutputLimit);
    }
    let count = identifiers.len();
    let user = write_user(
        owner,
        &relay_pointer,
        &mut identifiers,
        groups_prepared,
        organization_prepared,
        credentials_prepared,
        directory_prepared,
    )?;
    if identifiers.len() != count {
        target.insert("user".into(), Value::Array(identifiers));
    }

    let root = candidate.as_object_mut().ok_or(Refusal::ContextShape)?;
    let mut pool = root;
    for segment in ["event", "ecspect"] {
        pool = pool
            .entry(segment)
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or(Refusal::ContextShape)?;
    }
    let observations = pool
        .entry("user_source_observation")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or(Refusal::ContextShape)?;
    if observations.len() >= 4096 {
        return Err(Refusal::OutputLimit);
    }
    let reference = format!("{OBSERVATIONS}/{}", observations.len());
    observations.push(json!({
        "context": "reported_proxy_owner",
        "parent_ref": relay_pointer,
        "user": user,
    }));
    let proxy = candidate
        .pointer_mut(&format!("{relay_pointer}/ecspect/proxy"))
        .and_then(Value::as_object_mut)
        .ok_or(Refusal::Association)?;
    proxy.insert("owner_user_ref".into(), json!(reference));
    Ok(candidate)
}
