//! Locate a pre-existing permission capability within a separately admitted IAM analysis.
use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
};
use serde_json::{Map, Value};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Location {
    pub(super) analysis: usize,
    pub(super) service: usize,
    pub(super) capability: usize,
}

const ATTACK_MEMBERS: [(&str, &str); 3] = [
    ("tactic", "tactic"),
    ("technique", "technique"),
    ("sub_technique", "subtechnique"),
];

pub(super) struct Selection {
    pub(super) location: Location,
    pub(super) fresh_attack: Option<Value>,
}

struct Identity<'a> {
    uid: Option<&'a str>,
    name: Option<&'a str>,
    numeric: Option<i64>,
}

impl<'a> Identity<'a> {
    fn read(value: RawNode<'a>) -> Result<Self, Refusal> {
        if value.kind() != Kind::Object {
            return Err(Refusal::SourceValue);
        }
        let uid = text(value, "uid")?;
        let name = text(value, "name")?;
        let numeric = value
            .get("uid_numeric")
            .map(|value| {
                value
                    .number()
                    .and_then(|value| value.as_i64())
                    .ok_or(Refusal::SourceValue)
            })
            .transpose()?;
        if (numeric.is_some() && uid.is_none()) || (uid.is_none() && name.is_none()) {
            return Err(Refusal::SourceValue);
        }
        Ok(Self { uid, name, numeric })
    }

    fn native(&self) -> Value {
        let mut fields = Map::new();
        if let Some(uid) = self.uid {
            fields.insert("uid".into(), Value::from(uid));
        }
        if let Some(name) = self.name {
            fields.insert("name".into(), Value::from(name));
        }
        if let Some(numeric) = self.numeric {
            fields.insert("numeric_uid".into(), Value::from(numeric.to_string()));
        }
        Value::Object(fields)
    }

    fn matches(&self, native: RawNode<'_>) -> bool {
        self.uid
            .is_none_or(|uid| native.get("uid").and_then(RawNode::string) == Some(uid))
            && self
                .name
                .is_none_or(|name| native.get("name").and_then(RawNode::string) == Some(name))
            && self.numeric.is_none_or(|number| {
                native
                    .get("numeric_uid")
                    .and_then(RawNode::string)
                    .and_then(|value| value.parse::<i64>().ok())
                    == Some(number)
            })
    }
}

struct Attack<'a> {
    members: Vec<(&'static str, Identity<'a>)>,
    tactics: Option<Vec<Identity<'a>>>,
    version: Option<&'a str>,
}

impl<'a> Attack<'a> {
    fn read(source: RawNode<'a>) -> Result<Self, Refusal> {
        if source.kind() != Kind::Object {
            return Err(Refusal::SourceValue);
        }
        let mut members = Vec::new();
        for (field, target) in ATTACK_MEMBERS {
            if let Some(value) = source.get(field) {
                members.push((target, Identity::read(value)?));
            }
        }
        let tactics = source
            .get("tactics")
            .map(|list| {
                let entries = list.items().ok_or(Refusal::SourceValue)?;
                if entries.len() > 4096 {
                    return Err(Refusal::OutputLimit);
                }
                entries.map(Identity::read).collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
        if !members
            .iter()
            .map(|(_, value)| value)
            .chain(tactics.iter().flatten())
            .any(|value| value.uid.is_some())
        {
            return Err(Refusal::SourceContextIdentity);
        }
        Ok(Self {
            members,
            tactics,
            version: text(source, "version")?,
        })
    }

    fn native(&self) -> Result<Value, Refusal> {
        if self.members.is_empty() {
            return Err(Refusal::SourceValue);
        }
        let mut fields: Map<_, _> = self
            .members
            .iter()
            .map(|(key, value)| ((*key).into(), value.native()))
            .collect();
        if let Some(tactics) = &self.tactics {
            fields.insert(
                "tactics".into(),
                Value::Array(tactics.iter().map(Identity::native).collect()),
            );
        }
        if let Some(version) = self.version {
            fields.insert("framework_version".into(), Value::from(version));
        }
        Ok(Value::Object(fields))
    }

    fn matches(&self, native: RawNode<'_>) -> bool {
        self.version.is_none_or(|version| {
            native.get("framework_version").and_then(RawNode::string) == Some(version)
        }) && self.members.iter().all(|(field, witness)| {
            native
                .get(field)
                .is_some_and(|value| witness.matches(value))
        }) && self.tactics.as_ref().is_none_or(|tactics| {
            native
                .get("tactics")
                .and_then(RawNode::items)
                .is_some_and(|items| {
                    items.len() == tactics.len()
                        && items
                            .zip(tactics)
                            .all(|(item, witness)| witness.matches(item))
                })
        })
    }
}

pub(super) fn select(
    source: (RawNode<'_>, RawNode<'_>),
    analysis: usize,
    original: RawNode<'_>,
    staged: RawNode<'_>,
) -> Result<Selection, Refusal> {
    let namespace = text(source.0, "name")?.ok_or(Refusal::SourceValue)?;
    let attack = Attack::read(source.1.get("attack").ok_or(Refusal::SourceValue)?)?;
    let (service, before_owner) = service_owner(original, analysis, namespace)?;
    let (after_service, after_owner) = service_owner(staged, analysis, namespace)?;
    if service != after_service {
        return Err(Refusal::SourceContextIdentity);
    }
    let before = capabilities(before_owner)?;
    let after = capabilities(after_owner)?;
    if before.as_ref().is_none_or(|rows| rows.len() == 0)
        && after.as_ref().is_none_or(|rows| rows.len() == 0)
        && before_owner.same_value(after_owner)
    {
        return Ok(Selection {
            location: Location {
                analysis,
                service,
                capability: 0,
            },
            fresh_attack: Some(attack.native()?),
        });
    }
    let (capability, before_row) = locate(before, &attack)?;
    let (after_capability, after_row) = locate(after, &attack)?;
    if capability != after_capability || !before_row.same_value(after_row) {
        return Err(Refusal::SourceContextIdentity);
    }
    Ok(Selection {
        location: Location {
            analysis,
            service,
            capability,
        },
        fresh_attack: None,
    })
}

fn service_owner<'a>(
    record: RawNode<'a>,
    analysis: usize,
    namespace: &str,
) -> Result<(usize, RawNode<'a>), Refusal> {
    let services = record
        .get("event")
        .and_then(|event| event.get("ecspect"))
        .and_then(|event| event.get("permission_analysis"))
        .and_then(|rows| rows.at(analysis))
        .and_then(|row| row.get("service_analysis"))
        .and_then(RawNode::items)
        .ok_or(Refusal::SourceContextIdentity)?;
    let mut matching_services = services
        .enumerate()
        .filter(|(_, row)| row.get("namespace").and_then(RawNode::string) == Some(namespace));
    let (service, owner) = matching_services
        .next()
        .ok_or(Refusal::SourceContextIdentity)?;
    if matching_services.next().is_some() {
        return Err(Refusal::SourceContextIdentity);
    }
    Ok((service, owner))
}

fn capabilities<'a>(
    owner: RawNode<'a>,
) -> Result<Option<impl ExactSizeIterator<Item = RawNode<'a>>>, Refusal> {
    owner
        .get("attack_capabilities")
        .map(|value| value.items().ok_or(Refusal::ContextShape))
        .transpose()
}

fn locate<'a>(
    rows: Option<impl ExactSizeIterator<Item = RawNode<'a>>>,
    attack: &Attack<'_>,
) -> Result<(usize, RawNode<'a>), Refusal> {
    let mut matches = rows
        .ok_or(Refusal::SourceContextIdentity)?
        .enumerate()
        .filter(|(_, row)| row.get("attack").is_some_and(|value| attack.matches(value)));
    let result = matches.next().ok_or(Refusal::SourceContextIdentity)?;
    if matches.next().is_some() {
        return Err(Refusal::SourceContextIdentity);
    }
    Ok(result)
}

pub(super) fn unconverted_attack(source: RawNode<'_>) -> Result<Vec<String>, Refusal> {
    let mut output = Vec::new();
    let mut unknown = |record: RawNode<'_>, prefix: &str, known: &[&str]| {
        for (field, _) in record.members().ok_or(Refusal::SourceValue)? {
            if !known.contains(&field) {
                output.push(format!(
                    "{prefix}/{}",
                    field.replace('~', "~0").replace('/', "~1")
                ));
            }
        }
        Ok::<(), Refusal>(())
    };
    unknown(
        source,
        "",
        &["tactic", "tactics", "technique", "sub_technique", "version"],
    )?;
    for (field, _) in ATTACK_MEMBERS {
        if let Some(value) = source.get(field) {
            unknown(value, &format!("/{field}"), &["uid", "uid_numeric", "name"])?;
        }
    }
    if let Some(tactics) = source.get("tactics") {
        for (index, value) in tactics.items().ok_or(Refusal::SourceValue)?.enumerate() {
            unknown(
                value,
                &format!("/tactics/{index}"),
                &["uid", "uid_numeric", "name"],
            )?;
        }
    }
    Ok(output)
}

fn text<'a>(node: RawNode<'a>, field: &str) -> Result<Option<&'a str>, Refusal> {
    node.get(field)
        .map(|value| {
            value
                .string()
                .filter(|value| !value.trim().is_empty())
                .ok_or(Refusal::SourceValue)
        })
        .transpose()
}
