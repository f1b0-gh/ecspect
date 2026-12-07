//! Compile pinned finite vocabularies and build fields of a newly constructed record.
use super::*;
use crate::{
    conversion::{EnumerationRule, enumeration},
    model::Definition,
    raw_document::RawNode,
};

pub(super) fn check<'a>(
    g: &'a AnchoredRecordGroup,
    sources: &mut BTreeSet<&'a String>,
    targets: &mut BTreeSet<&'a String>,
) -> Result<(), Error> {
    // Existing text targets are relative, whereas enumeration targets are absolute.
    let mut owned: Vec<String> = targets.iter().map(|s| s.to_string()).collect();
    for rule in &g.enumerations {
        if !name(&rule.source_field)
            || !name(&rule.source_label_field)
            || !sources.insert(&rule.source_field)
            || !sources.insert(&rule.source_label_field)
            || rule.native_detail.is_some()
            || !rule.target_validation.is_all_contexts()
            || rule.meaning.trim().is_empty()
            || rule.meaning.len() > 4096
            || rule.known_values.is_empty()
            || rule.known_values.len() > 256
        {
            return Err(invalid(
                "anchored enumeration requires bounded unique source members and direct targets",
            ));
        }
        let mut ids = BTreeSet::new();
        let mut values = BTreeSet::new();
        for item in &rule.known_values {
            if item.source_id == 99
                || !ids.insert(item.source_id)
                || !name(&item.target_value)
                || !values.insert(&item.target_value)
            {
                return Err(invalid("invalid anchored enumeration table"));
            }
        }
        for target in [
            &rule.target_path,
            &rule.target_label_path,
            &rule.target_unmapped_path,
        ] {
            let relative = g.enum_leaf(target)?;
            if owned
                .iter()
                .any(|p| super::super::record_groups::overlaps(p, relative))
            {
                return Err(invalid(
                    "anchored enumeration target overlaps another member",
                ));
            }
            owned.push(relative.into());
        }
    }
    Ok(())
}

pub(super) struct Prepared {
    pair: enumeration::Prepared,
    label_required: bool,
}
pub(super) fn prepare(
    g: &AnchoredRecordGroup,
    attrs: &Map<String, Value>,
    catalogue: &Catalogue,
    ecs: &EcsReference,
) -> Result<Vec<Prepared>, Error> {
    g.enumerations
        .iter()
        .map(|rule| {
            let label = attrs
                .get(&rule.source_label_field)
                .ok_or_else(|| invalid("missing anchored enum label"))?;
            let id = attrs
                .get(&rule.source_field)
                .ok_or_else(|| invalid("missing anchored enum ID"))?;
            for attr in [label, id] {
                if !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                    || !matches!(
                        attr["requirement"].as_str(),
                        Some("required" | "recommended" | "optional")
                    )
                {
                    return Err(invalid(
                        "anchored enum source requires explicit scalar presence",
                    ));
                }
            }
            let owner = match catalogue.typed_definition(&rule.target_object)? {
                Definition::NativeObject(v) | Definition::ExtensionObject(v) => v,
                _ => {
                    return Err(invalid(
                        "anchored enumeration requires a native metadata owner",
                    ));
                }
            };
            for target in [&rule.target_path, &rule.target_label_path] {
                if !owner
                    .fields
                    .iter()
                    .any(|f| &f.path == target && f.kind == "keyword" && !f.deprecated)
                {
                    return Err(invalid(
                        "anchored enum target and label require current native keyword metadata",
                    ));
                }
            }
            Ok(Prepared {
                pair: enumeration::Prepared::compile_object(rule, attrs, &owner, ecs)?,
                label_required: label["requirement"] == "required",
            })
        })
        .collect()
}
pub(super) fn check_target(rule: &EnumerationRule, plan: &ValidationPlan) -> Result<(), Error> {
    for (path, text) in [
        (&rule.target_path, true),
        (&rule.target_label_path, true),
        (&rule.target_unmapped_path, false),
    ] {
        if !plan.occurrence_scalar(path, text) {
            return Err(invalid(
                "anchored enumeration target type or cardinality differs",
            ));
        }
    }
    enumeration::check_occurrence_values(rule, plan)
}
impl Prepared {
    pub(super) fn build(
        &self,
        g: &AnchoredRecordGroup,
        rule: &EnumerationRule,
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let (sp, tp) = pointers;
        let (values, fields) = output;
        let id_node = record.get(&rule.source_field);
        let label_node = record.get(&rule.source_label_field);
        let id = id_node.and_then(|n| n.number()).and_then(|n| n.as_u64());
        let label = label_node.and_then(|n| n.string());
        if (id_node.is_some() && id.is_none())
            || (label_node.is_some() && label.is_none())
            || (self.label_required && label.is_none())
        {
            return Err(Refusal::SourceValue);
        }
        self.pair.check_pair(id, label)?;
        let known = id.and_then(|id| rule.known_values.iter().find(|v| v.source_id == id));
        // Charge before copying strings into owned output data.
        charge(
            budget,
            label.map_or(0, str::len) + known.map_or(0, |v| v.target_value.len()),
        )?;
        for (source, target, value) in [
            (
                &rule.source_field,
                &rule.target_path,
                known.map(|v| Value::String(v.target_value.clone())),
            ),
            (
                &rule.source_label_field,
                &rule.target_label_path,
                label.map(|v| Value::String(v.into())),
            ),
            (
                &rule.source_field,
                &rule.target_unmapped_path,
                id.filter(|id| rule.is_unmapped(*id)).map(Value::from),
            ),
        ] {
            let Some(value) = value else { continue };
            let leaf = g.enum_leaf(target).map_err(|_| Refusal::Representation)?;
            charge(
                budget,
                sp.len() + tp.len() + source.len() + leaf.len() * 2 + 64,
            )?;
            insert(values, leaf, value)?;
            fields.push(RecordPair {
                source: format!("{sp}/{source}"),
                target: format!("{tp}/{}", leaf.replace('.', "/")),
            });
        }
        Ok(())
    }
}
fn insert(values: &mut Map<String, Value>, path: &str, value: Value) -> Result<(), Refusal> {
    let mut fields = path.split('.').peekable();
    let mut current = values;
    while let Some(field) = fields.next() {
        if fields.peek().is_none() {
            if current.insert(field.into(), value).is_some() {
                return Err(Refusal::Representation);
            }
            return Ok(());
        }
        current = current
            .entry(field.to_owned())
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .ok_or(Refusal::Representation)?;
    }
    Err(Refusal::Representation)
}
