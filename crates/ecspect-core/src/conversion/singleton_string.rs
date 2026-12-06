//! Exact text inside scalar owners, with independent identity for existing facts.
use super::{Error, Refusal, Rule, SingletonStringRule, SourceObjectSelector, invalid};
use crate::{
    packages::retirement::observe,
    raw_document::{Kind, RawNode},
    validation::ValidationPlan,
};
use serde_json::Value;

fn text_attribute(value: &Value) -> bool {
    value["type"] == "string_t"
        && matches!(value.get("is_array"), None | Some(Value::Bool(false)))
        && value.get("enum").is_none()
        && matches!(
            value["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        )
}
pub(super) fn check_source<'a>(
    r: &SingletonStringRule,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    let selector = SourceObjectSelector::from_reference(
        reference,
        class,
        &r.object_path().collect::<Vec<_>>(),
    )?;
    if !selector.is_singleton() || selector.object_type() != r.source_object {
        return Err(invalid(
            "singleton string requires declared scalar source owners",
        ));
    }
    let attrs = &reference["objects"][&r.source_object]["attributes"];
    let leaf = &attrs[&r.source_value_field];
    if !text_attribute(leaf) || !text_attribute(&attrs[&r.owner_witness.source_field]) {
        return Err(invalid(
            "singleton string and witness require scalar source text without enum",
        ));
    }
    Ok(leaf)
}
pub(super) fn check_target(
    r: &SingletonStringRule,
    plan: &ValidationPlan,
    rules: &[Rule],
) -> Result<(), Error> {
    let (owner, _) = r
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("singleton target owner missing"))?;
    let witness = format!("{owner}.{}", r.owner_witness.target_field);
    if !plan.object_selector(owner)?.is_singleton()
        || !plan.singleton_scalar(&r.target_path, true)
        || !plan.singleton_scalar(&witness, true)
        || !plan.replacement_is_current_base_field(&witness)
    {
        return Err(invalid(
            "singleton text target and witness require unconditional scalar owners and text leaves",
        ));
    }
    super::object_integer::independent(&witness, rules)
}
pub(super) struct Prepared {
    path: Vec<(String, bool)>,
    leaf: String,
    value_required: bool,
    witness_required: bool,
    source_witness: String,
    target_witness: String,
    target_owner: Vec<String>,
    target_leaf: String,
}
impl Prepared {
    pub(super) fn compile(
        r: &SingletonStringRule,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        let leaf = check_source(r, reference, class)?;
        let object = &reference["objects"][&r.source_object];
        if object.get("constraints").is_some()
            || object["attributes"].as_object().is_none_or(|attrs| {
                attrs.iter().any(|(name, attr)| {
                    attr["requirement"] == "required"
                        && name != &r.source_value_field
                        && name != &r.owner_witness.source_field
                })
            })
        {
            return Err(invalid("unsupported singleton string source constraints"));
        }
        let mut attrs = &reference["classes"][class]["attributes"];
        let mut path = Vec::new();
        for key in r.object_path() {
            let attr = &attrs[key];
            if !matches!(
                attr["requirement"].as_str(),
                Some("required" | "recommended" | "optional")
            ) {
                return Err(invalid(
                    "singleton string parent requires explicit presence policy",
                ));
            }
            path.push((key.to_owned(), attr["requirement"] == "required"));
            let name = attr["object_type"]
                .as_str()
                .ok_or_else(|| invalid("missing source owner"))?;
            attrs = &reference["objects"][name]["attributes"];
        }
        let (owner, target_leaf) = r
            .target_path
            .rsplit_once('.')
            .ok_or_else(|| invalid("singleton target owner missing"))?;
        Ok(Self {
            path,
            leaf: r.source_value_field.clone(),
            value_required: leaf["requirement"] == "required",
            witness_required: object["attributes"][&r.owner_witness.source_field]["requirement"]
                == "required",
            source_witness: r.owner_witness.source_field.clone(),
            target_witness: r.owner_witness.target_field.clone(),
            target_owner: owner.split('.').map(str::to_owned).collect(),
            target_leaf: target_leaf.into(),
        })
    }
    fn owner<'a>(&self, mut root: RawNode<'a>) -> Result<Option<RawNode<'a>>, Refusal> {
        for (key, required) in &self.path {
            if root.kind() != Kind::Object {
                return Err(Refusal::SourceValue);
            }
            let Some(child) = root.get(key) else {
                return if *required {
                    Err(Refusal::SourceValue)
                } else {
                    Ok(None)
                };
            };
            if child.kind() != Kind::Object {
                return Err(Refusal::SourceValue);
            }
            root = child;
        }
        Ok(Some(root))
    }
    pub(super) fn value<'a>(&self, root: RawNode<'a>) -> Result<Option<RawNode<'a>>, Refusal> {
        let Some(owner) = self.owner(root)? else {
            return Ok(None);
        };
        let value = owner.get(&self.leaf);
        let witness = owner.get(&self.source_witness);
        if value.is_some_and(|v| v.string().is_none())
            || (value.is_none() && self.value_required)
            || witness.is_some_and(|v| v.string().is_none())
            || (witness.is_none() && self.witness_required)
        {
            return Err(Refusal::SourceValue);
        }
        Ok(value)
    }
    pub(super) fn check_owner(
        &self,
        source: RawNode<'_>,
        base: RawNode<'_>,
    ) -> Result<(), Refusal> {
        if self.value(source)?.is_none() {
            return Ok(());
        }
        let path = self
            .target_owner
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let target = observe(base, &path);
        let Some(owner) = target.node else {
            return Ok(());
        };
        let members = owner.members().ok_or(Refusal::Representation)?;
        if members
            .into_iter()
            .all(|(name, _)| name == self.target_leaf)
        {
            return Ok(());
        }
        let source = self.owner(source)?.ok_or(Refusal::SourceValue)?;
        let left = source
            .get(&self.source_witness)
            .and_then(|n| n.string())
            .filter(|s| !s.trim().is_empty())
            .ok_or(Refusal::ContextRequirement)?;
        let right = owner
            .get(&self.target_witness)
            .and_then(|n| n.string())
            .filter(|s| !s.trim().is_empty())
            .ok_or(Refusal::ContextRequirement)?;
        if left != right {
            return Err(Refusal::TargetConflict);
        }
        Ok(())
    }
}
