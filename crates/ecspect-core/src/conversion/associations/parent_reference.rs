//! A scalar source parent represented by native pointer-array membership.
use super::{
    AssociationDeclaration, Error, OccurrencePair, ReferenceVerification, TargetScopeVerification,
    TargetTextScope, child_field_name, invalid,
};
use crate::{
    conversion::{SourceObjectSelection, SourceObjectSelector},
    raw_document::{Limits, RawDocument},
    validation::{NativeObjectSelection, NativeObjectSelector},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TargetParentReference {
    pub owner: String,
    /// Absence is allowed only for a statically singleton native parent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<TargetTextScope>,
    #[serde(default, skip_serializing_if = "ParentReferenceOrder::is_source")]
    pub order: ParentReferenceOrder,
    pub references: String,
}
/// Source order remains the default. Membership still requires exact canonical
/// coverage of the native domain, but explicitly permits a different source order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ParentReferenceOrder {
    #[default]
    Source,
    Membership,
}
impl ParentReferenceOrder {
    fn is_source(&self) -> bool {
        *self == Self::Source
    }
}
fn is_false(value: &bool) -> bool {
    !*value
}
/// Parent presence and canonical membership locations, including empty sections.
#[derive(Debug, Serialize)]
pub struct ParentReferenceVerification {
    pub declaration: TargetParentReference,
    pub source_absent: Vec<String>,
    pub target_absent: Vec<String>,
    pub target_empty_collections: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_scope: Option<TargetScopeVerification>,
    /// No source owner has the optional projected field. No parent proof is claimed.
    #[serde(skip_serializing_if = "is_false")]
    pub skipped_no_source_projection: bool,
    pub links: Vec<ReferenceVerification>,
}
pub(super) struct ParentReferencePlan {
    source: SourceObjectSelector,
    target: NativeObjectSelector,
    declaration: TargetParentReference,
}
impl ParentReferencePlan {
    pub(super) fn new(
        source: SourceObjectSelector,
        target: NativeObjectSelector,
        declaration: TargetParentReference,
    ) -> Result<Self, Error> {
        if let Some(scope) = &declaration.scope {
            scope.check()?;
            if target.ancestor_count() != 0 || declaration.references == scope.field {
                return Err(invalid(
                    "scoped parent requires the existing direct native owner contract",
                ));
            }
        } else if !target.is_singleton() {
            return Err(invalid(
                "unscoped native parent must be statically singleton",
            ));
        }
        if !source.is_singleton()
            || source.ancestor_count() != 0
            || declaration.owner.is_empty()
            || declaration.owner.len() > 1024
            || declaration.owner.chars().any(char::is_control)
            || !child_field_name(&declaration.references)
            || target.child_path(0, &declaration.references)?
                != format!("{}.{}", declaration.owner, declaration.references)
        {
            return Err(invalid(
                "bounded scalar source parent and native parent references required",
            ));
        }
        Ok(Self {
            source,
            target,
            declaration,
        })
    }

    pub(super) fn verify(
        &self,
        input: &RawDocument<'_>,
        context: &RawDocument<'_>,
        source_leaves: (&SourceObjectSelection<'_>, Option<&BTreeMap<String, usize>>),
        native: &NativeObjectSelection<'_>,
        association: &AssociationDeclaration,
        skip_no_projection: bool,
    ) -> Result<(Option<OccurrencePair>, ParentReferenceVerification), Error> {
        let (leaves, original_positions) = source_leaves;
        let source = self.source.select(input)?;
        let mut target = self.target.select(context)?;
        if skip_no_projection {
            if !leaves.occurrences.is_empty() || !association.pairs.is_empty() {
                return Err(invalid(
                    "cannot skip parent verification for projected source owners",
                ));
            }
            return Ok((
                None,
                ParentReferenceVerification {
                    declaration: self.declaration.clone(),
                    source_absent: source.absent,
                    target_absent: target.absent,
                    target_empty_collections: target.empty_collections,
                    target_scope: None,
                    skipped_no_source_projection: true,
                    links: Vec::new(),
                },
            ));
        }
        let target_scope = if let Some(scope) = &self.declaration.scope {
            let mut excluded = Vec::new();
            for parent in &target.occurrences {
                let value = parent
                    .value
                    .get(&scope.field)
                    .and_then(|v| v.string())
                    .ok_or_else(|| {
                        invalid("native parent discriminator missing or not scalar text")
                    })?;
                if value != scope.value {
                    excluded.push(parent.pointer.clone());
                }
            }
            target.occurrences.retain(|parent| {
                parent.value.get(&scope.field).and_then(|v| v.string())
                    == Some(scope.value.as_str())
            });
            Some(TargetScopeVerification {
                scope: scope.clone(),
                excluded,
            })
        } else {
            None
        };
        if source.occurrences.len() > 1 || source.occurrences.len() != target.occurrences.len() {
            return Err(invalid(
                "source/native parent presence or uniqueness differs",
            ));
        }
        let mut links = Vec::new();
        let pair = match (source.occurrences.first(), target.occurrences.first()) {
            (Some(source), Some(target)) => {
                if leaves
                    .occurrences
                    .iter()
                    .any(|leaf| leaf.ancestors.as_slice() != [source.pointer.as_str()])
                {
                    return Err(invalid(
                        "leaf does not belong to the selected source parent",
                    ));
                }
                let references = target
                    .value
                    .get(&self.declaration.references)
                    .and_then(|v| v.items())
                    .ok_or_else(|| invalid("native parent requires a pointer array"))?;
                if references.len() > 4096 || references.len() != native.occurrences.len() {
                    return Err(invalid(
                        "native parent membership must cover the selected target domain",
                    ));
                }
                let selected = native
                    .occurrences
                    .iter()
                    .map(|leaf| leaf.pointer.as_str())
                    .collect::<BTreeSet<_>>();
                let sources = leaves
                    .occurrences
                    .iter()
                    .enumerate()
                    .map(|(index, leaf)| {
                        let position = match original_positions {
                            Some(positions) => positions
                                .get(&leaf.pointer)
                                .copied()
                                .ok_or_else(|| invalid("original source position missing"))?,
                            None => index,
                        };
                        Ok((leaf.pointer.as_str(), position))
                    })
                    .collect::<Result<BTreeMap<_, _>, Error>>()?;
                let mut locations = BTreeMap::new();
                for (index, reference) in references.enumerate() {
                    let pointer = reference
                        .string()
                        .filter(|p| selected.contains(p))
                        .ok_or_else(|| {
                            invalid("parent reference is not a canonical selected target")
                        })?;
                    let location =
                        format!("{}/{}/{index}", target.pointer, self.declaration.references);
                    if locations.insert(pointer, (index, location)).is_some() {
                        return Err(invalid("duplicate parent membership reference"));
                    }
                }
                let mut bytes = 0_usize;
                for leaf in &association.pairs {
                    let source_index = sources
                        .get(leaf.source.as_str())
                        .ok_or_else(|| invalid("parent membership source is not selected"))?;
                    let (reference_index, reference) =
                        locations.get(leaf.target.as_str()).ok_or_else(|| {
                            invalid("associated target is outside native parent membership")
                        })?;
                    // Verify order under explicit pairs; never infer pairs from indices.
                    if self.declaration.order == ParentReferenceOrder::Source
                        && source_index != reference_index
                    {
                        return Err(invalid(
                            "native parent reference order differs from source order",
                        ));
                    }
                    bytes = bytes
                        .saturating_add(leaf.source.len())
                        .saturating_add(leaf.target.len())
                        .saturating_add(reference.len());
                    if bytes > Limits::default().max_bytes {
                        return Err(invalid("parent membership evidence budget exceeded"));
                    }
                    links.push(ReferenceVerification {
                        source: leaf.source.clone(),
                        reference: reference.clone(),
                        target: leaf.target.clone(),
                    });
                }
                Some(OccurrencePair {
                    source: source.pointer.clone(),
                    target: target.pointer.clone(),
                })
            }
            (None, None) if leaves.occurrences.is_empty() && native.occurrences.is_empty() => None,
            _ => {
                return Err(invalid(
                    "parent absent while associated records are present",
                ));
            }
        };
        Ok((
            pair,
            ParentReferenceVerification {
                declaration: self.declaration.clone(),
                source_absent: source.absent,
                target_absent: target.absent,
                target_empty_collections: target.empty_collections,
                target_scope,
                skipped_no_source_projection: false,
                links,
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        conversion::{ObjectAssociationPlan, TextWitness, hash},
        validation::SchemaCompiler,
    };
    use serde_json::{Value, json};

    // Synthetic ECS slots test traversal mechanics only; no catalogue mapping is admitted.
    fn plan(
        parent_field: &str,
        array_parent: bool,
        refs: &str,
    ) -> Result<ObjectAssociationPlan, Error> {
        let reference = json!({"classes":{"test":{"uid":1,"attributes":{
            "section":{"type":"object_t","object_type":"section","is_array":array_parent},
            "other":{"type":"object_t","object_type":"section"}
        }}},"objects":{"section":{"attributes":{"records":{"type":"object_t","object_type":"record","is_array":true}}},
            "record":{"attributes":{"rdata":{"type":"string_t"}}}}});
        let schema=SchemaCompiler::new(Default::default())?.compile(serde_json::from_value(json!({"format_version":1,"fields":{
            "file":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}},
            "process":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"},"args":{"cardinality":"array"}}}
        }}))?)?;
        ObjectAssociationPlan::new_with_target_parent_reference(
            SourceObjectSelector::from_reference(&reference, "test", &["section", "records"])?,
            schema.object_selector("file")?,
            vec![TextWitness {
                source_depth: 0,
                source_field: "rdata".into(),
                target_depth: 0,
                target_field: "name".into(),
            }],
            SourceObjectSelector::from_reference(&reference, "test", &[parent_field])?,
            schema.object_selector("process")?,
            TargetParentReference {
                owner: "process".into(),
                scope: Some(TargetTextScope {
                    field: "name".into(),
                    value: "query".into(),
                }),
                order: ParentReferenceOrder::Source,
                references: refs.into(),
            },
        )
    }
    const RAW: &[u8] =
        br#"{"class_uid":1,"section":{"records":[{"rdata":"same"},{"rdata":"same"}]}}"#;
    fn context() -> Value {
        json!({"file":[{"name":"same"},{"name":"same"}],"process":[
            {"name":"query","args":["/file/1","/file/0"]},{"name":"other","args":[]}
        ]})
    }
    fn association(raw: &[u8], context: &[u8], empty: bool) -> AssociationDeclaration {
        AssociationDeclaration {
            source_sha256: hash(raw),
            context_sha256: hash(context),
            pairs: if empty {
                vec![]
            } else {
                vec![
                    OccurrencePair {
                        source: "/section/records/0".into(),
                        target: "/file/1".into(),
                    },
                    OccurrencePair {
                        source: "/section/records/1".into(),
                        target: "/file/0".into(),
                    },
                ]
            },
        }
    }
    #[test]
    fn exact_parent_membership_survives_reordered_equal_values() -> Result<(), Error> {
        let plan = plan("section", false, "args")?;
        let supplied = serde_json::to_vec(&context())?;
        let report = plan.verify(RAW, &supplied, &association(RAW, &supplied, false))?;
        assert_eq!(
            report.parents,
            vec![OccurrencePair {
                source: "/section".into(),
                target: "/process/0".into()
            }]
        );
        let parent = report
            .parent_reference
            .ok_or_else(|| invalid("parent evidence"))?;
        assert_eq!(
            parent
                .target_scope
                .ok_or_else(|| invalid("parent scope evidence"))?
                .excluded,
            vec!["/process/1"]
        );
        assert_eq!(parent.links[0].reference, "/process/0/args/0");
        assert_eq!(parent.links[0].target, "/file/1");
        for refs in [
            json!(["/file/0"]),
            json!(["/file/0", "/file/0"]),
            json!(["/file/1", "/file/01"]),
            json!(["/file/1", "/process/0"]),
            json!(["/file/1", null]),
            json!(null),
        ] {
            let mut wrong = context();
            wrong["process"][0]["args"] = refs;
            let wrong = serde_json::to_vec(&wrong)?;
            assert!(
                plan.verify(RAW, &wrong, &association(RAW, &wrong, false))
                    .is_err()
            );
        }
        Ok(())
    }
    #[test]
    fn empty_parent_is_distinct_from_absent_parent_and_duplicate_parent() -> Result<(), Error> {
        let plan = plan("section", false, "args")?;
        let raw = br#"{"class_uid":1,"section":{"records":[]}}"#;
        let context = br#"{"file":[],"process":[{"name":"query","args":[]}]}"#;
        let report = plan.verify(raw, context, &association(raw, context, true))?;
        assert_eq!(report.parents.len(), 1);
        assert_eq!(report.source_empty_collections, vec!["/section/records"]);
        let absent = br#"{"class_uid":1}"#;
        assert!(
            plan.verify(absent, context, &association(absent, context, true))
                .is_err()
        );
        let no_parent = br#"{"file":[],"process":[{"name":"other","args":[]}]}"#;
        assert!(
            plan.verify(raw, no_parent, &association(raw, no_parent, true))
                .is_err()
        );
        let report = plan.verify(absent, no_parent, &association(absent, no_parent, true))?;
        assert!(report.parents.is_empty());
        assert_eq!(
            report
                .parent_reference
                .ok_or_else(|| invalid("parent evidence"))?
                .source_absent,
            vec!["/section"]
        );
        let duplicate =
            br#"{"file":[],"process":[{"name":"query","args":[]},{"name":"query","args":[]}]}"#;
        assert!(
            plan.verify(raw, duplicate, &association(raw, duplicate, true))
                .is_err()
        );
        Ok(())
    }
    #[test]
    fn parent_reference_configuration_and_runtime_work_are_bounded() -> Result<(), Error> {
        assert!(plan("other", false, "args").is_err());
        assert!(plan("section", true, "args").is_err());
        for refs in ["", "args.child", "name"] {
            assert!(plan("section", false, refs).is_err());
        }
        let plan = plan("section", false, "args")?;
        let raw = br#"{"class_uid":1,"section":{"records":[]}}"#;
        let context = serde_json::to_vec(
            &json!({"file":[],"process":[{"name":"query","args":vec!["/file/0";4097]}]}),
        )?;
        assert!(
            plan.verify(raw, &context, &association(raw, &context, true))
                .is_err()
        );
        for marker in [json!(null), json!(["query"]), json!(1)] {
            let context =
                serde_json::to_vec(&json!({"file":[],"process":[{"name":marker,"args":[]}]}))?;
            assert!(
                plan.verify(raw, &context, &association(raw, &context, true))
                    .is_err()
            );
        }
        Ok(())
    }
    #[test]
    fn reference_order_follows_source_order_not_declaration_list_order() -> Result<(), Error> {
        let plan = plan("section", false, "args")?;
        let context = serde_json::to_vec(&context())?;
        let mut declaration = association(RAW, &context, false);
        let expected = plan.verify(RAW, &context, &declaration)?;
        declaration.pairs.reverse();
        let reordered_declaration = plan.verify(RAW, &context, &declaration)?;
        assert_eq!(reordered_declaration.pairs, expected.pairs);
        assert_eq!(reordered_declaration.parents, expected.parents);
        let mut wrong: Value = serde_json::from_slice(&context)?;
        wrong["process"][0]["args"] = json!(["/file/0", "/file/1"]);
        let wrong = serde_json::to_vec(&wrong)?;
        assert!(
            plan.verify(RAW, &wrong, &association(RAW, &wrong, false))
                .is_err()
        );
        Ok(())
    }
}
