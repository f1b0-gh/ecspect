//! Preserve each reported accessor occurrence and its observed identity values.
use super::{Error, Refusal, SourceObjectSelector, anchored_records::RecordPair, invalid};
use crate::{
    model::relations::ValueType,
    packages::transition::edit::{
        LocatedEdit, Segment, render_at_and_append_objects, render_text_appends_at,
    },
    raw_document::{RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

pub(super) const SOURCE: &str = "access_analysis_result";
pub(super) const TARGET: &str = "event.ecspect.access_analysis.accessors";
pub(super) const POOL: &str = "related.user";
const SOURCE_LIST: &str = "/access_analysis_result/accessors";
const TARGET_LIST: &str = "/event/ecspect/access_analysis/accessors";
const POOL_POINTER: &str = "/related/user";
const LIST: &[Segment<'_>] = &[
    Segment::Key("event"),
    Segment::Key("ecspect"),
    Segment::Key("access_analysis"),
    Segment::Key("accessors"),
];
const VALUES: &[Segment<'_>] = &[Segment::Key("related"), Segment::Key("user")];
const REFERENCES: [(&str, &str, &str); 6] = [
    ("uid", "uid_ref", "accessor_uid_ref"),
    ("uid_alt", "alternate_uid_ref", "accessor_alternate_uid_ref"),
    ("uid_numeric", "numeric_uid_ref", "accessor_numeric_uid_ref"),
    ("name", "name_ref", "accessor_name_ref"),
    ("full_name", "full_name_ref", "accessor_full_name_ref"),
    ("email_addr", "email_ref", "accessor_email_ref"),
];
const DIRECT: [(&str, &str); 3] = [
    ("has_mfa", "mfa_device_assigned"),
    ("phone_number", "phone_number"),
    ("forward_addr", "forward_address"),
];
const MAX_ITEMS: usize = 4096;

pub(super) fn check(reference: &Value, class: &str, plan: &ValidationPlan) -> Result<(), Error> {
    let parent = SourceObjectSelector::from_reference(reference, class, &[SOURCE])?;
    let accesses = SourceObjectSelector::from_reference(reference, class, &[SOURCE, "accessors"])?;
    if parent.object_type() != SOURCE
        || !parent.is_singleton()
        || accesses.object_type() != "user"
        || accesses.is_singleton()
        || reference["objects"][SOURCE]["attributes"]["accessors"]["requirement"] != "required"
        || plan.object_selector(TARGET)?.is_scalar_leaf()
    {
        return Err(invalid(
            "Unexpected IAM accessor source or native ownership shape",
        ));
    }
    for (_, field, binding) in REFERENCES {
        plan.check_reference_binding(
            binding,
            &format!("{TARGET}.{field}"),
            POOL,
            Some(ValueType::String),
        )?;
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct Projection {
    pub candidate: Option<String>,
    pub roots: Vec<RecordPair>,
    pub fields: Vec<RecordPair>,
    pub unconverted: Vec<String>,
    pub empty: bool,
}

struct Values<'a> {
    previous: Vec<&'a str>,
    added: Vec<String>,
    positions: BTreeMap<String, usize>,
}

impl<'a> Values<'a> {
    fn new(root: RawNode<'a>) -> Result<Self, Refusal> {
        let previous = match resolve_pointer(root, POOL_POINTER) {
            None => Vec::new(),
            Some(values) => {
                let values = values.items().ok_or(Refusal::ContextShape)?;
                if values.len() > MAX_ITEMS {
                    return Err(Refusal::OutputLimit);
                }
                values
                    .map(|value| value.string().ok_or(Refusal::ContextShape))
                    .collect::<Result<Vec<_>, _>>()?
            }
        };
        let mut positions = BTreeMap::new();
        for (index, value) in previous.iter().enumerate() {
            positions.entry((*value).into()).or_insert(index);
        }
        Ok(Self {
            previous,
            added: Vec::new(),
            positions,
        })
    }

    fn pointer(&mut self, value: &str) -> Result<String, Refusal> {
        let next = self.previous.len() + self.added.len();
        let index = match self.positions.entry(value.into()) {
            std::collections::btree_map::Entry::Occupied(entry) => *entry.get(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                if next >= MAX_ITEMS {
                    return Err(Refusal::OutputLimit);
                }
                entry.insert(next);
                self.added.push(value.into());
                next
            }
        };
        Ok(format!("{POOL_POINTER}/{index}"))
    }
}

fn project_row(
    source: RawNode<'_>,
    index: usize,
    values: &mut Values<'_>,
    result: &mut Projection,
) -> Result<Value, Refusal> {
    if source.get("uid").is_none()
        && (source.get("name").is_none() || source.get("uid_numeric").is_some())
    {
        return Err(Refusal::SourceValue);
    }
    let mut row = Map::from_iter([("binding".into(), json!("observed_identifiers"))]);
    let source_path = format!("{SOURCE_LIST}/{index}");
    let target_path = format!("{TARGET_LIST}/{index}");
    result.roots.push(RecordPair {
        source: source_path.clone(),
        target: target_path.clone(),
    });
    for (member, value) in source.members().ok_or(Refusal::SourceValue)? {
        let member_path = format!(
            "{source_path}/{}",
            member.replace('~', "~0").replace('/', "~1")
        );
        let (field, encoded) =
            if let Some((_, field, _)) = REFERENCES.iter().find(|(name, _, _)| *name == member) {
                let pointer = if member == "uid_numeric" {
                    let value = value
                        .number()
                        .and_then(|value| value.as_i64())
                        .ok_or(Refusal::SourceValue)?;
                    values.pointer(&value.to_string())?
                } else {
                    values.pointer(value.string().ok_or(Refusal::SourceValue)?)?
                };
                (*field, json!(pointer))
            } else if let Some((_, field)) = DIRECT.iter().find(|(name, _)| *name == member) {
                let encoded = if member == "has_mfa" {
                    json!(value.boolean().ok_or(Refusal::SourceValue)?)
                } else {
                    json!(value.string().ok_or(Refusal::SourceValue)?)
                };
                (*field, encoded)
            } else {
                result.unconverted.push(member_path);
                continue;
            };
        row.insert(field.into(), encoded);
        result.fields.push(RecordPair {
            source: member_path,
            target: format!("{target_path}/{field}"),
        });
    }
    Ok(Value::Object(row))
}

fn populated(root: RawNode<'_>, expected: &[Value]) -> Result<bool, Refusal> {
    let Some(list) = resolve_pointer(root, TARGET_LIST) else {
        return Ok(false);
    };
    let items = list.items().ok_or(Refusal::ContextShape)?;
    if items.len() == 0 && !expected.is_empty() {
        return Ok(false);
    }
    if items.len() != expected.len() {
        return Err(Refusal::TargetConflict);
    }
    for (item, expected) in items.zip(expected) {
        let expected = expected.as_object().ok_or(Refusal::Representation)?;
        let members = item.members().ok_or(Refusal::ContextShape)?;
        if members.count() != expected.len()
            || expected.iter().any(|(key, expected)| {
                !item.get(key).is_some_and(|value| match expected {
                    Value::String(text) => value.string() == Some(text.as_str()),
                    Value::Bool(flag) => value.boolean() == Some(*flag),
                    _ => false,
                })
            })
        {
            return Err(Refusal::TargetConflict);
        }
    }
    Ok(true)
}

pub(super) fn project(
    source: RawNode<'_>,
    original: RawNode<'_>,
    staged: RawNode<'_>,
) -> Result<Projection, Refusal> {
    let mut result = Projection::default();
    let Some(parent) = source.get(SOURCE) else {
        return Ok(result);
    };
    let list = parent
        .get("accessors")
        .and_then(RawNode::items)
        .ok_or(Refusal::SourceValue)?;
    if list.len() > MAX_ITEMS {
        return Err(Refusal::OutputLimit);
    }
    result.unconverted.extend(
        parent
            .members()
            .ok_or(Refusal::SourceValue)?
            .filter(|(key, _)| *key != "accessors")
            .map(|(key, _)| format!("/{SOURCE}/{}", key.replace('~', "~0").replace('/', "~1"))),
    );
    let mut values = Values::new(staged)?;
    let rows = list
        .enumerate()
        .map(|(index, source)| project_row(source, index, &mut values, &mut result))
        .collect::<Result<Vec<_>, _>>()?;
    result.empty = rows.is_empty();
    let original_populated = populated(original, &rows)?;
    let staged_populated = populated(staged, &rows)?;
    if original_populated && !staged_populated || staged_populated && !values.added.is_empty() {
        return Err(Refusal::TargetConflict);
    }
    if original_populated
        && !values
            .previous
            .starts_with(&Values::new(original)?.previous)
    {
        return Err(Refusal::TargetConflict);
    }
    if staged_populated {
        return Ok(result);
    }
    let all_values = values
        .previous
        .iter()
        .copied()
        .chain(values.added.iter().map(String::as_str));
    let data = serde_json::to_vec(&json!({"rows":rows,"values":all_values.collect::<Vec<_>>()}))
        .map_err(|_| Refusal::Representation)?;
    let data = RawDocument::parse(&data).map_err(|_| Refusal::OutputLimit)?;
    let proposed = data.root().get("rows").ok_or(Refusal::Representation)?;
    let identifiers = data.root().get("values").ok_or(Refusal::Representation)?;
    let mut edits = Vec::new();
    if result.empty {
        edits.push(LocatedEdit {
            value: proposed,
            target: LIST,
        });
    }
    let append_values = !values.added.is_empty() && resolve_pointer(staged, POOL_POINTER).is_some();
    if !values.added.is_empty() && !append_values {
        edits.push(LocatedEdit {
            value: identifiers,
            target: VALUES,
        });
    }
    let appends = proposed
        .items()
        .ok_or(Refusal::Representation)?
        .map(|value| LocatedEdit {
            value,
            target: LIST,
        })
        .collect::<Vec<_>>();
    let output = render_at_and_append_objects(staged, &edits, &appends)
        .map_err(|_| Refusal::TargetConflict)?
        .ok_or(Refusal::OutputLimit)?;
    result.candidate = if append_values {
        let output = RawDocument::parse(output.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        Some(
            render_text_appends_at(
                output.root(),
                &[LocatedEdit {
                    value: identifiers,
                    target: VALUES,
                }],
            )
            .map_err(|_| Refusal::TargetConflict)?
            .ok_or(Refusal::OutputLimit)?,
        )
    } else {
        Some(output)
    };
    Ok(result)
}
