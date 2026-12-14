//! Referenced scalar source owners projected into explicitly associated native occurrences.
use super::{
    Error, ObjectAssociationPlan, ObjectStringRule, ReferenceWitness, Rule, SourceObjectSelector,
    TextWitness, invalid, object_integer,
};
use crate::{
    raw_document::{Kind, RawNode},
    validation::ValidationPlan,
};
use serde_json::Value;

pub(super) fn check_source<'a>(
    r: &ObjectStringRule,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    let source = SourceObjectSelector::from_reference(
        reference,
        class,
        &r.object_path().collect::<Vec<_>>(),
    )?;
    if source.object_type() != r.source_object || !source.is_singleton() {
        return Err(invalid(
            "referenced string requires the declared scalar source owner path",
        ));
    }
    let leaf = &reference["objects"][&r.source_object]["attributes"][&r.source_value_field];
    if leaf["type"] != "string_t"
        || !matches!(leaf.get("is_array"), None | Some(Value::Bool(false)))
        || leaf.get("enum").is_some()
    {
        return Err(invalid(
            "referenced object string requires a scalar string without enum",
        ));
    }
    Ok(leaf)
}
fn source_witness(
    path: &[&str],
    projected: &[&str],
    reference: &Value,
    class: &str,
    depth: usize,
    field: &str,
) -> Result<(), Error> {
    let end = path
        .len()
        .checked_sub(depth)
        .filter(|n| *n > 0)
        .ok_or_else(|| invalid("source reference witness ancestor missing"))?;
    let owner = SourceObjectSelector::from_reference(reference, class, &path[..end])?;
    let attr = &reference["objects"][owner.object_type()]["attributes"][field];
    if attr["type"] != "string_t"
        || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        || (depth == 0 && projected.contains(&field))
    {
        return Err(invalid(
            "reference identity requires independent declared scalar source text",
        ));
    }
    Ok(())
}
pub(super) fn compile(
    r: &ObjectStringRule,
    reference: &Value,
    class: &str,
    plan: &ValidationPlan,
    rules: &[Rule],
) -> Result<ObjectAssociationPlan, Error> {
    check_source(r, reference, class)?;
    let source = SourceObjectSelector::from_reference(
        reference,
        class,
        &r.object_path().collect::<Vec<_>>(),
    )?;
    let (owner, _) = r
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("string target owner missing"))?;
    let target = plan.object_selector(owner)?;
    if !plan.occurrence_scalar(&r.target_path, true) {
        return Err(invalid(
            "object string requires a current unconditional native scalar string",
        ));
    }
    let association = compile_witnesses(
        DirectWitnesses {
            source_path: &r.object_path().collect::<Vec<_>>(),
            projected: &[&r.source_value_field],
            text: &r.witnesses,
            references: &r.reference_witnesses,
        },
        reference,
        class,
        plan,
        rules,
        (source, target),
    )?;
    if r.preserve_unmatched_targets {
        association.with_preserved_referenced_owners()
    } else {
        Ok(association)
    }
}

pub(super) struct DirectWitnesses<'a> {
    pub source_path: &'a [&'a str],
    pub projected: &'a [&'a str],
    pub text: &'a [TextWitness],
    pub references: &'a [ReferenceWitness],
}

pub(super) fn compile_witnesses(
    witnesses: DirectWitnesses<'_>,
    reference: &Value,
    class: &str,
    plan: &ValidationPlan,
    rules: &[Rule],
    (source, target): (
        SourceObjectSelector,
        crate::validation::NativeObjectSelector,
    ),
) -> Result<ObjectAssociationPlan, Error> {
    for witness in witnesses.text {
        source_witness(
            witnesses.source_path,
            witnesses.projected,
            reference,
            class,
            witness.source_depth,
            &witness.source_field,
        )?;
        let path = target.child_path(witness.target_depth, &witness.target_field)?;
        if !plan.occurrence_scalar(&path, true) {
            return Err(invalid(
                "object string witness requires current scalar native text",
            ));
        }
        object_integer::independent(&path, rules)?;
    }
    let mut references = Vec::new();
    for witness in witnesses.references {
        source_witness(
            witnesses.source_path,
            witnesses.projected,
            reference,
            class,
            witness.source_depth,
            &witness.source_field,
        )?;
        let pointer = target.child_path(witness.target_depth, &witness.target_field)?;
        let referenced = plan.object_selector(&witness.referenced_owner)?;
        let identity = referenced.child_path(0, &witness.referenced_field)?;
        for path in [&pointer, &identity] {
            if !plan.occurrence_scalar(path, true) {
                return Err(invalid(
                    "reference pointer and identity require current scalar native text",
                ));
            }
            object_integer::independent(path, rules)?;
        }
        references.push((witness.clone(), referenced));
    }
    ObjectAssociationPlan::new(source, target, witnesses.text.to_vec())?
        .with_reference_witnesses(references)
}
#[derive(Clone, Copy)]
enum RequiredType {
    Text,
    Timestamp,
}
struct SourceOwner {
    field: String,
    required: bool,
    fields: Vec<(String, RequiredType)>,
}
pub(super) struct Prepared {
    owners: Vec<SourceOwner>,
}
impl Prepared {
    pub(super) fn compile(
        r: &ObjectStringRule,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        check_source(r, reference, class)?;
        Self::compile_source_path(r.object_path(), reference, class)
    }

    pub(super) fn compile_source_path<'a>(
        path: impl Iterator<Item = &'a str>,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        let mut attributes = &reference["classes"][class]["attributes"];
        let mut owners = Vec::new();
        for field in path {
            let attr = &attributes[field];
            if !matches!(
                attr["requirement"].as_str(),
                Some("required" | "recommended" | "optional")
            ) {
                return Err(invalid("source owner requires explicit presence policy"));
            }
            let name = attr["object_type"]
                .as_str()
                .ok_or_else(|| invalid("source owner missing"))?;
            let object = &reference["objects"][name];
            if object.get("constraints").is_some() {
                return Err(invalid(
                    "unsupported referenced string source object constraints",
                ));
            }
            let next = object["attributes"]
                .as_object()
                .ok_or_else(|| invalid("source attributes missing"))?;
            let mut fields = Vec::new();
            for (name, leaf) in next {
                if !matches!(
                    leaf["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                ) {
                    return Err(invalid("source member requires explicit presence policy"));
                }
                if leaf["requirement"] != "required" {
                    continue;
                }
                if !matches!(leaf.get("is_array"), None | Some(Value::Bool(false)))
                    || leaf.get("enum").is_some()
                {
                    return Err(invalid("unsupported required source member constraint"));
                }
                let kind = match leaf["type"].as_str() {
                    Some("string_t") => RequiredType::Text,
                    Some("timestamp_t") => RequiredType::Timestamp,
                    _ => return Err(invalid("unsupported required source member type")),
                };
                fields.push((name.clone(), kind));
            }
            owners.push(SourceOwner {
                field: field.into(),
                required: attr["requirement"] == "required",
                fields,
            });
            attributes = &object["attributes"];
        }
        Ok(Self { owners })
    }
    pub(super) fn validate(&self, mut value: RawNode<'_>) -> Result<(), Error> {
        for owner in &self.owners {
            let Some(child) = value.get(&owner.field) else {
                return if owner.required {
                    Err(invalid("required source owner absent"))
                } else {
                    Ok(())
                };
            };
            if child.kind() != Kind::Object {
                return Err(invalid("scalar source owner required"));
            }
            for (field, kind) in &owner.fields {
                let member = child.get(field);
                let valid = match kind {
                    RequiredType::Text => member
                        .and_then(|v| v.string())
                        .is_some_and(|v| !v.is_empty()),
                    RequiredType::Timestamp => member
                        .and_then(|v| v.number())
                        .and_then(|v| v.as_i64())
                        .is_some(),
                };
                if !valid {
                    return Err(invalid(
                        "required source identity or timestamp missing or invalid",
                    ));
                }
            }
            value = child;
        }
        Ok(())
    }
}
