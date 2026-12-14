//! Attach exact organization and organizational-unit facts to their reporting Proxy User.
use super::{Refusal, source_presence::Plan};
use crate::{
    Error,
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{Kind, RawDocument, RawNode},
    validation::resolve_pointer,
};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

const MAX_ORGANIZATIONS: usize = 4096;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Placement {
    role: String,
    donor: String,
    field: String,
}

pub struct ReportedOwnerOrganization {
    presence: Plan,
    organization: Placement,
    unit: Placement,
}

impl ReportedOwnerOrganization {
    pub fn compile(projection: Value, reference: &Value) -> Result<Self, Error> {
        let binding = &reference["objects"]["user"]["attributes"]["org"];
        let attributes = reference["objects"]["organization"]["attributes"]
            .as_object()
            .ok_or_else(|| Error::Invalid("Missing Organization source attributes".into()))?;
        let expected = ["name", "ou_name", "ou_uid", "uid", "uid_numeric"];
        if binding["type"] != "object_t"
            || binding["object_type"] != "organization"
            || !matches!(binding.get("is_array"), None | Some(Value::Bool(false)))
            || attributes
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>()
                != BTreeSet::from(expected)
            || expected.iter().any(|key| {
                let kind = if *key == "uid_numeric" {
                    "long_t"
                } else {
                    "string_t"
                };
                attributes[*key]["type"] != kind
                    || !matches!(
                        attributes[*key].get("is_array"),
                        None | Some(Value::Bool(false))
                    )
            })
        {
            return Err(Error::Invalid(
                "The pinned scalar Proxy User Organization changed".into(),
            ));
        }
        let [organization, unit] = serde_json::from_value::<[Placement; 2]>(projection)?;
        if organization.donor != "associated_organization"
            || organization.role != "proxy_user_organization"
            || organization.field != "proxy_organization_ref"
            || unit.donor != "organizational_unit"
            || unit.role != "proxy_user_organization_unit"
            || unit.field != "proxy_organization_unit_ref"
        {
            return Err(Error::Invalid(
                "Unexpected Proxy User organization ownership".into(),
            ));
        }
        let presence = Plan::compile_projection(
            reference,
            "organization",
            &[("organization", "uid_numeric", "uid")],
        )?;
        Ok(Self {
            presence,
            organization,
            unit,
        })
    }

    pub fn append(
        &self,
        mut candidate: Value,
        source: RawNode<'_>,
        relay_index: usize,
    ) -> Result<Value, Refusal> {
        let Some(org) = source.get("owner").and_then(|owner| owner.get("org")) else {
            return Ok(candidate);
        };
        self.presence
            .validate(org)
            .map_err(|_| Refusal::SourceValue)?;
        let relay = format!("/related/{relay_index}");
        let relay_record = candidate
            .pointer(&format!("{relay}/ecspect/proxy"))
            .ok_or(Refusal::Association)?;
        if relay_record.get("context").and_then(Value::as_str) != Some("proxy_address") {
            return Err(Refusal::Association);
        }
        let user = relay_record
            .get("owner_user_ref")
            .and_then(Value::as_str)
            .ok_or(Refusal::Association)?
            .to_owned();
        let witness = candidate
            .pointer(&user)
            .and_then(Value::as_object)
            .ok_or(Refusal::Association)?;
        if witness.get("context").and_then(Value::as_str) != Some("reported_proxy_owner")
            || witness.get("parent_ref").and_then(Value::as_str) != Some(relay.as_str())
        {
            return Err(Refusal::Association);
        }

        let mut writes = Vec::new();
        for (field, record) in self.records(org, &user)? {
            let Some(record) = record else {
                if witness.contains_key(field) {
                    return Err(Refusal::TargetWithoutSource);
                }
                continue;
            };
            if let Some(previous) = witness.get(field) {
                let pointer = previous.as_str().ok_or(Refusal::Association)?;
                position(pointer)?;
                if candidate.pointer(pointer) != Some(&record) {
                    return Err(Refusal::TargetConflict);
                }
            } else {
                writes.push((field, record));
            }
        }
        if writes.is_empty() {
            return Ok(candidate);
        }
        let pool = candidate
            .as_object_mut()
            .ok_or(Refusal::ContextShape)?
            .entry("organization")
            .or_insert_with(|| json!([]));
        // A caller validates the whole candidate before publishing, so a
        // scalar reference that cannot survive promotion causes refusal.
        if pool.is_object() {
            *pool = Value::Array(vec![std::mem::take(pool)]);
        }
        let pool = pool.as_array_mut().ok_or(Refusal::ContextShape)?;
        if pool.len().saturating_add(writes.len()) > MAX_ORGANIZATIONS {
            return Err(Refusal::OutputLimit);
        }
        let start = pool.len();
        let mut links = Vec::with_capacity(writes.len());
        for (index, (field, record)) in writes.into_iter().enumerate() {
            pool.push(record);
            links.push((
                field.to_owned(),
                json!(format!("/organization/{}", start + index)),
            ));
        }
        candidate
            .pointer_mut(&user)
            .and_then(Value::as_object_mut)
            .ok_or(Refusal::Association)?
            .extend(links);
        Ok(candidate)
    }

    fn records(&self, org: RawNode<'_>, user: &str) -> Result<[(&str, Option<Value>); 2], Refusal> {
        let primary = org.get("uid").and_then(RawNode::string);
        let numeric = org
            .get("uid_numeric")
            .and_then(RawNode::number)
            .and_then(|value| value.as_i64());
        let identity = match (primary, numeric) {
            (Some(uid), Some(number)) => Some((json!([uid, number.to_string()]), true)),
            (Some(uid), None) => Some((Value::from(uid), false)),
            _ => None,
        };
        let unit = org
            .get("ou_uid")
            .and_then(RawNode::string)
            .map(|uid| (Value::from(uid), false));
        let records = [
            (
                &self.organization,
                identity,
                org.get("name").and_then(RawNode::string),
            ),
            (
                &self.unit,
                unit,
                org.get("ou_name").and_then(RawNode::string),
            ),
        ];
        if records
            .iter()
            .all(|(_, id, name)| id.is_none() && name.is_none())
        {
            return Err(Refusal::SourceValue);
        }

        Ok(records.map(|(placement, id, label)| {
            if id.is_none() && label.is_none() {
                return (placement.field.as_str(), None);
            }
            let mut fields = Map::new();
            if let Some(label) = label {
                fields.insert("name".into(), Value::from(label));
            }
            let mut context = json!({"context":{"role":placement.role,"proxy_user_ref":user}});
            if let Some((id, pair)) = id {
                fields.insert("id".into(), id);
                if pair {
                    context["structure"] = json!({"identity_layout":"producer_numeric"});
                }
            }
            fields.insert("ecspect".into(), context);
            (placement.field.as_str(), Some(Value::Object(fields)))
        }))
    }

    /// Attach only the organizations reported for managers in the selected relay.
    pub fn project_managers(
        &self,
        raw_user: RawNode<'_>,
        context: &RawDocument<'_>,
        relay: &str,
    ) -> Result<String, Refusal> {
        let claims = super::source_owned::proxy_directory_managers::attachment_owners(
            raw_user, context, relay,
        )?;
        let root = context.root();
        let pool = root.get("organization");
        let count = match pool {
            None => 0,
            Some(pool) if pool.kind() == Kind::Object => 1,
            Some(pool) => pool.items().ok_or(Refusal::ContextShape)?.len(),
        };
        let mut pending = Vec::new();
        for claim in claims.iter().skip(1) {
            let user = format!("/event/ecspect/user_source_observation/{}", claim.index);
            let occurrence = resolve_pointer(root, &user).ok_or(Refusal::Association)?;
            let records = match claim.source.get("org") {
                None => [
                    (self.organization.field.as_str(), None),
                    (self.unit.field.as_str(), None),
                ],
                Some(org) => {
                    self.presence
                        .validate(org)
                        .map_err(|_| Refusal::SourceValue)?;
                    self.records(org, &user)?
                }
            };
            for (field, candidate) in records {
                match (occurrence.get(field), candidate) {
                    (None, None) => {}
                    (Some(_), None) => return Err(Refusal::TargetWithoutSource),
                    (Some(previous), Some(candidate)) => {
                        let pointer = previous.string().ok_or(Refusal::Association)?;
                        position(pointer)?;
                        let previous =
                            resolve_pointer(root, pointer).ok_or(Refusal::Association)?;
                        let data =
                            serde_json::to_vec(&candidate).map_err(|_| Refusal::Representation)?;
                        let candidate =
                            RawDocument::parse(&data).map_err(|_| Refusal::OutputLimit)?;
                        if !previous.same_value(candidate.root()) {
                            return Err(Refusal::TargetConflict);
                        }
                    }
                    (None, Some(candidate)) => pending.push((claim.index, field, candidate)),
                }
            }
        }
        if pending.is_empty() {
            return context.write_compact().map_err(|_| Refusal::Representation);
        }
        if count.saturating_add(pending.len()) > MAX_ORGANIZATIONS {
            return Err(Refusal::OutputLimit);
        }
        let rows = pending
            .iter()
            .map(|(_, _, row)| serde_json::to_vec(row))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Refusal::Representation)?;
        let rows = rows
            .iter()
            .map(|row| RawDocument::parse(row))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Refusal::OutputLimit)?;
        let links = (count..count + pending.len())
            .map(|index| serde_json::to_vec(&format!("/organization/{index}")))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Refusal::Representation)?;
        let links = links
            .iter()
            .map(|link| RawDocument::parse(link))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Refusal::OutputLimit)?;
        let user_paths = pending
            .iter()
            .map(|(index, field, _)| {
                [
                    Segment::Key("event"),
                    Segment::Key("ecspect"),
                    Segment::Key("user_source_observation"),
                    Segment::Index(*index),
                    Segment::Key(field),
                ]
            })
            .collect::<Vec<_>>();
        let pool_path = [Segment::Key("organization")];
        let field_edits = links
            .iter()
            .zip(&user_paths)
            .map(|(link, path)| LocatedEdit {
                value: link.root(),
                target: path,
            })
            .collect::<Vec<_>>();
        let appends = rows
            .iter()
            .map(|row| LocatedEdit {
                value: row.root(),
                target: &pool_path,
            })
            .collect::<Vec<_>>();
        let scalar_path = pool
            .filter(|pool| pool.kind() == Kind::Object)
            .map(|_| pool_path.as_slice());
        let scalar_paths = scalar_path.as_slice();
        edit::render_at_and_append_objects_wrapping_scalars(
            root,
            &field_edits,
            &appends,
            scalar_paths,
        )
        .map_err(|_| Refusal::ContextShape)?
        .ok_or(Refusal::OutputLimit)
    }
}

fn position(pointer: &str) -> Result<usize, Refusal> {
    let tail = pointer
        .strip_prefix("/organization/")
        .ok_or(Refusal::Association)?;
    let index = tail.parse::<usize>().map_err(|_| Refusal::Association)?;
    if tail != index.to_string() {
        return Err(Refusal::TargetConflict);
    }
    Ok(index)
}
