use super::*;
use crate::model::fields::ValueDependency;

#[derive(PartialEq)]
pub(super) enum Predicate {
    Equals,
    Contains(Option<String>),
}
pub(super) struct ValueDependencyPlan {
    pub(super) field: String,
    pub(super) predicate: Predicate,
    pub(super) value: Literal,
    pub(super) alternatives: Vec<Vec<String>>,
}
pub(super) fn scalar_field<'a>(body: &'a Body, path: &str) -> Option<&'a Field> {
    body.fields.get(path).or_else(|| {
        body.fields.iter().find_map(|(name, field)| {
            let suffix = path.strip_prefix(&format!("{name}."))?;
            if !field.predicate_owner {
                return None;
            }
            scalar_field(field.body.as_ref()?, suffix)
        })
    })
}
pub(super) fn compile(
    dependencies: Vec<ValueDependency>,
    common: &Body,
) -> Result<Vec<ValueDependencyPlan>, Error> {
    let mut out: Vec<ValueDependencyPlan> = Vec::new();
    for dependency in dependencies {
        let trigger = common.fields.get(&dependency.field).ok_or_else(|| {
            invalid(
                &dependency.field,
                "value dependency requires a declared local trigger",
            )
        })?;
        let (value, predicate, selected) = match (dependency.equals, dependency.contains) {
            (Some(value), None) if trigger.cardinality == Cardinality::Scalar => {
                (value, Predicate::Equals, trigger)
            }
            (None, Some(contains))
                if trigger.native_predicate
                    && trigger.cardinality == Cardinality::Array
                    && matches!(trigger.representation, Representation::Normal) =>
            {
                let selected = if let Some(field) = &contains.field {
                    trigger
                        .body
                        .as_ref()
                        .and_then(|body| scalar_field(body, field))
                        .filter(|field| field.cardinality == Cardinality::Scalar)
                        .ok_or_else(|| {
                            invalid(field, "contains requires an explicit common scalar leaf")
                        })?
                } else {
                    trigger
                };
                (
                    contains.equals,
                    Predicate::Contains(contains.field),
                    selected,
                )
            }
            _ => {
                return Err(invalid(
                    &dependency.field,
                    "exactly one compatible equals/contains mode required",
                ));
            }
        };
        if !(value.is_string() || value.is_boolean() || value.is_i64() || value.is_u64()) {
            return Err(invalid(
                &dependency.field,
                "value predicate requires a string, boolean or integer literal",
            ));
        }
        if !selected.native_predicate || !selected.domain.source_valid(&value) {
            return Err(invalid(
                &dependency.field,
                "value predicate requires an admitted native/custom primitive literal",
            ));
        }
        let value = Literal::from_value(&value)?;
        if !selected.domain.literal_valid(&value)
            || (!selected.values.is_empty() && !selected.values.contains(&value))
        {
            return Err(invalid(
                &dependency.field,
                "value predicate conflicts with native/local vocabulary",
            ));
        }
        if out
            .iter()
            .any(|d| d.field == dependency.field && d.predicate == predicate && d.value == value)
        {
            return Err(invalid(&dependency.field, "duplicate value predicate"));
        }
        if dependency.any_of.is_empty()
            || dependency.any_of.iter().any(|group| {
                group.is_empty()
                    || group.iter().collect::<BTreeSet<_>>().len() != group.len()
                    || group.iter().any(|field| !common.fields.contains_key(field))
            })
        {
            return Err(invalid(
                &dependency.field,
                "value dependency requires nonempty alternatives of declared local fields",
            ));
        }
        out.push(ValueDependencyPlan {
            field: dependency.field,
            predicate,
            value,
            alternatives: dependency.any_of,
        });
    }
    Ok(out)
}
impl ValueDependencyPlan {
    pub(super) fn validate(
        &self,
        common: &Body,
        node: RawNode<'_>,
        path: &str,
        out: &mut Vec<Diagnostic>,
    ) {
        if !common.present(node, &self.field) {
            return;
        }
        let Ok(Some(trigger)) = lookup(node, &self.field) else {
            return;
        };
        let matches = match &self.predicate {
            Predicate::Equals => self.value.matches(trigger),
            Predicate::Contains(field) => trigger.items().is_some_and(|mut items| {
                items.any(|item| {
                    let selected = match field {
                        Some(field) => lookup(item, field).ok().flatten(),
                        None => Some(item),
                    };
                    selected.is_some_and(|value| self.value.matches(value))
                })
            }),
        };
        if matches
            && !self
                .alternatives
                .iter()
                .any(|group| group.iter().all(|p| common.present(node, p)))
        {
            diagnostic(
                out,
                "dependent_values",
                &pointer(path, &self.field),
                "matching value requires a complete presence alternative",
            );
        }
    }
}
