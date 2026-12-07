//! Complete finite code/label pairs use catalogue metadata and the pinned source table.
use super::{Construction, Error, Refusal, charge, insert_member, invalid, name, path, reserve};
use crate::{
    catalogue::Catalogue,
    conversion::{EnumerationRule, anchored_records::RecordPair, enumeration},
    ecs::EcsReference,
    model::Definition,
    raw_document::RawNode,
    validation::ValidationPlan,
};
use serde_json::{Map, Value};
use std::collections::BTreeSet;

pub(super) struct Prepared {
    rule: EnumerationRule,
    pair: enumeration::Prepared,
    targets: [String; 3],
}
pub(super) fn compile(
    rules: Vec<EnumerationRule>,
    attributes: &Map<String, Value>,
    target: &str,
    native: &ValidationPlan,
    catalogue: Option<&Catalogue>,
    sources: &mut BTreeSet<String>,
    targets: &mut BTreeSet<String>,
) -> Result<Vec<Prepared>, Error> {
    if rules.is_empty() {
        return Ok(Vec::new());
    }
    let catalogue = catalogue
        .ok_or_else(|| invalid("record enumerations require explicit catalogue metadata"))?;
    let ecs = EcsReference::load()?;
    let mut prepared = Vec::new();
    for rule in rules {
        if !name(&rule.source_field)
            || !name(&rule.source_label_field)
            || !sources.insert(rule.source_field.clone())
            || !sources.insert(rule.source_label_field.clone())
            || rule.native_detail.is_some()
            || !rule.target_validation.is_all_contexts()
            || rule.meaning.trim().is_empty()
            || rule.meaning.len() > 4096
            || rule.known_values.is_empty()
            || rule.known_values.len() > 256
        {
            return Err(invalid("invalid or overlapping source-owned enumeration"));
        }
        for member in [&rule.source_field, &rule.source_label_field] {
            let attribute = attributes
                .get(member)
                .ok_or_else(|| invalid("record enum source missing"))?;
            if !matches!(attribute.get("is_array"), None | Some(Value::Bool(false)))
                || !matches!(
                    attribute["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                )
            {
                return Err(invalid(
                    "record enum requires declared scalar source members",
                ));
            }
        }
        let mut ids = BTreeSet::new();
        let mut values = BTreeSet::new();
        for item in &rule.known_values {
            if item.source_id == 99
                || !ids.insert(item.source_id)
                || !name(&item.target_value)
                || !values.insert(&item.target_value)
            {
                return Err(invalid("invalid or duplicate record enumeration table"));
            }
        }
        let owner = match catalogue.typed_definition(&rule.target_object)? {
            Definition::NativeObject(value) | Definition::ExtensionObject(value) => value,
            _ => {
                return Err(invalid(
                    "record enumeration requires a catalogue object owner",
                ));
            }
        };
        let mut relative = Vec::new();
        for (destination, kind, text) in [
            (&rule.target_path, "keyword", true),
            (&rule.target_label_path, "keyword", true),
            (&rule.target_unmapped_path, "long", false),
        ] {
            let member = destination
                .strip_prefix(target)
                .and_then(|s| s.strip_prefix('.'))
                .filter(|s| path(s))
                .ok_or_else(|| invalid("record enum target must descend from its record"))?;
            if !reserve(targets, member)
                || !native.occurrence_scalar(destination, text)
                || !owner.fields.iter().any(|field| {
                    field.path == *destination && field.kind == kind && !field.deprecated
                })
            {
                return Err(invalid(
                    "record enum target overlaps or lacks current native metadata",
                ));
            }
            relative.push(member.to_owned());
        }
        let pair = enumeration::Prepared::compile_object(&rule, attributes, &owner, &ecs)?;
        enumeration::check_occurrence_values(&rule, native)?;
        prepared.push(Prepared {
            rule,
            pair,
            targets: relative
                .try_into()
                .map_err(|_| invalid("record enum target count"))?,
        });
    }
    Ok(prepared)
}
impl Prepared {
    pub(super) fn project(
        &self,
        source: RawNode<'_>,
        sp: &str,
        tp: &str,
        work: &mut Construction<'_>,
        output: &mut Map<String, Value>,
    ) -> Result<(), Refusal> {
        let id_node = source.get(&self.rule.source_field);
        let label_node = source.get(&self.rule.source_label_field);
        let id = id_node.and_then(|n| n.number()).and_then(|n| n.as_u64());
        let label = label_node.and_then(RawNode::string);
        if id_node.is_some() && id.is_none() || label_node.is_some() && label.is_none() {
            return Err(Refusal::SourceValue);
        }
        self.pair.check_pair(id, label)?;
        let known = id.and_then(|id| self.rule.known_values.iter().find(|v| v.source_id == id));
        charge(
            &mut work.budget,
            label.map_or(0, str::len).saturating_mul(6) + known.map_or(0, |v| v.target_value.len()),
        )?;
        for (source_name, target, value) in [
            (
                &self.rule.source_field,
                &self.targets[0],
                known.map(|v| Value::String(v.target_value.clone())),
            ),
            (
                &self.rule.source_label_field,
                &self.targets[1],
                label.map(|v| Value::String(v.into())),
            ),
            (
                &self.rule.source_field,
                &self.targets[2],
                id.filter(|id| self.rule.is_unmapped(*id)).map(Value::from),
            ),
        ] {
            let Some(value) = value else {
                continue;
            };
            charge(
                &mut work.budget,
                sp.len() + tp.len() + source_name.len() + target.len() * 2 + 128,
            )?;
            insert_member(output, target, value)?;
            work.fields.push(RecordPair {
                source: format!("{sp}/{source_name}"),
                target: format!("{tp}/{}", target.replace('.', "/")),
            });
        }
        Ok(())
    }
}
