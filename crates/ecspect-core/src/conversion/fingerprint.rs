//! A scalar reported fingerprint, with three explicitly authored enum mappings.
use super::{
    EnumValue, EnumerationRule, Error, FingerprintComponent, RawFingerprintRule,
    SourceObjectSelector, TargetValidation, enumeration, invalid,
};
use crate::{
    catalogue::Catalogue,
    ecs::EcsReference,
    model::{Definition, definitions::ObjectDef},
    raw_document::{Kind, RawNode},
    validation::ValidationPlan,
};
use serde_json::{Map, Value};

pub(super) const MEMBERS: [&str; 7] = [
    "value",
    "algorithm_id",
    "algorithm",
    "encoding_id",
    "encoding",
    "serialization_id",
    "serialization",
];

// Compile-time adapters reuse the same enum admission as ordinary ID/label pairs.
// The small declaration is copied here; event data is always borrowed.
fn enumeration_rule(
    r: &RawFingerprintRule,
    id: &str,
    label: &str,
    c: &FingerprintComponent,
) -> EnumerationRule {
    EnumerationRule {
        source_field: id.to_owned(),
        source_label_field: label.to_owned(),
        target_path: c.target_path.clone(),
        target_label_path: c.target_label_path.clone(),
        target_unmapped_path: c.target_unmapped_path.clone(),
        target_object: r.metadata_object.clone(),
        known_values: c
            .known_values
            .iter()
            .map(|v| EnumValue {
                source_id: v.source_id,
                target_value: v.target_value.clone(),
            })
            .collect(),
        auxiliary_fields: None,
        native_detail: None,
        require_other_label: false,
        target_validation: TargetValidation::AllContexts,
        meaning: r.meaning.clone(),
    }
}

fn owner(catalogue: &Catalogue, id: &str) -> Result<ObjectDef, Error> {
    match catalogue.typed_definition(id)? {
        Definition::NativeObject(v) | Definition::ExtensionObject(v) => Ok(v),
        _ => Err(invalid(
            "fingerprint target owner must be an object declaration",
        )),
    }
}

fn fingerprint_members<'a>(
    source: &'a Value,
    object: &str,
) -> Result<&'a Map<String, Value>, Error> {
    let attrs = source["objects"][object]["attributes"]
        .as_object()
        .ok_or_else(|| invalid("missing fingerprint source members"))?;
    if attrs.len() != MEMBERS.len()
        || MEMBERS.iter().any(|key| !attrs.contains_key(*key))
        || attrs["value"]["type"] != "file_hash_t"
        || attrs["value"]["requirement"] != "required"
        || !matches!(
            attrs["value"].get("is_array"),
            None | Some(Value::Bool(false))
        )
        || attrs["value"].get("enum").is_some()
        || attrs["algorithm_id"]["requirement"] != "required"
    {
        return Err(invalid("unsupported fingerprint source structure"));
    }
    Ok(attrs)
}

pub(super) struct Prepared {
    pairs: [enumeration::Prepared; 3],
    paths: [String; 8],
    required: bool,
}
pub(super) struct Pair<'a> {
    pub code: Option<u64>,
    pub original: Option<RawNode<'a>>,
    pub label: Option<RawNode<'a>>,
}
pub(super) struct Reported<'a> {
    pub value: RawNode<'a>,
    pub pairs: [Pair<'a>; 3],
}

impl Prepared {
    pub(super) fn compile(
        r: &RawFingerprintRule,
        source: &Value,
        class: &str,
        catalogue: &Catalogue,
        ecs: &EcsReference,
    ) -> Result<Self, Error> {
        let selector = SourceObjectSelector::from_reference(source, class, &[&r.source_field])?;
        if !selector.is_singleton() || selector.object_type() != r.source_object {
            return Err(invalid(
                "raw fingerprint requires its declared scalar source object",
            ));
        }
        let attrs = fingerprint_members(source, &r.source_object)?;
        let field = ecs
            .fields
            .get(&r.target_path)
            .ok_or_else(|| invalid("missing official ECS event fingerprint"))?;
        if field.kind != "keyword" || field.many || !field.values.is_empty() {
            return Err(invalid(
                "ECS event fingerprint must be unconstrained scalar keyword",
            ));
        }
        let metadata = owner(catalogue, &r.metadata_object)?;
        let unmapped = owner(catalogue, &r.unmapped_object)?;
        for (_, _, c) in r.components() {
            for (path, kind) in c.targets() {
                let declared = if path == c.target_path {
                    &metadata
                } else {
                    &unmapped
                };
                if ecs.fields.contains_key(path)
                    || !declared
                        .fields
                        .iter()
                        .any(|f| f.path == path && f.kind == kind && !f.deprecated)
                {
                    return Err(invalid(
                        "fingerprint owner lacks a current native field of the required type",
                    ));
                }
            }
        }
        let compile = |id, label, component| {
            enumeration::Prepared::compile(
                &enumeration_rule(r, id, label, component),
                attrs,
                &metadata,
                ecs,
            )
        };
        Ok(Self {
            pairs: [
                compile("algorithm_id", "algorithm", &r.algorithm)?,
                compile("encoding_id", "encoding", &r.encoding)?,
                compile("serialization_id", "serialization", &r.serialization)?,
            ],
            paths: std::array::from_fn(|i| {
                if i == 0 {
                    r.source_field.clone()
                } else {
                    format!("{}.{}", r.source_field, MEMBERS[i - 1])
                }
            }),
            required: source["classes"][class]["attributes"][&r.source_field]["requirement"]
                == "required",
        })
    }

    /// Compile the same parser for fingerprint objects within a reported collection.
    pub(super) fn compile_reported_members(
        rule: &RawFingerprintRule,
        source: &Value,
    ) -> Result<Self, Error> {
        if rule.source_object != "fingerprint" {
            return Err(invalid("Expected the pinned fingerprint vocabulary"));
        }
        let attrs = fingerprint_members(source, &rule.source_object)?;
        let compile = |id, label, component: &FingerprintComponent| {
            enumeration::Prepared::compile_pair(
                attrs,
                id,
                label,
                component
                    .known_values
                    .iter()
                    .map(|case| case.source_id)
                    .chain([0, 99])
                    .collect(),
                false,
            )
        };
        Ok(Self {
            pairs: [
                compile("algorithm_id", "algorithm", &rule.algorithm)?,
                compile("encoding_id", "encoding", &rule.encoding)?,
                compile("serialization_id", "serialization", &rule.serialization)?,
            ],
            paths: std::array::from_fn(|index| {
                if index == 0 {
                    "fingerprints".into()
                } else {
                    format!("fingerprints.{}", MEMBERS[index - 1])
                }
            }),
            required: true,
        })
    }

    pub(super) fn compile_hassh(
        rule: &super::ReportedHasshRule,
        source: &Value,
        class: &str,
        catalogue: &Catalogue,
        ecs: &EcsReference,
    ) -> Result<Self, Error> {
        let role = SourceObjectSelector::from_reference(source, class, &[&rule.source_field])?;
        let hash = SourceObjectSelector::from_reference(
            source,
            class,
            &[&rule.source_field, "fingerprint"],
        )?;
        let members = &source["objects"]["hassh"]["attributes"];
        if class != "ssh_activity"
            || role.object_type() != "hassh"
            || !role.is_singleton()
            || hash.object_type() != "fingerprint"
            || !hash.is_singleton()
            || members.as_object().map(serde_json::Map::len) != Some(2)
            || members["algorithm"]["type"] != "string_t"
            || members["algorithm"]["is_array"] == true
            || members["algorithm"]["requirement"] != "recommended"
            || members["fingerprint"]["requirement"] != "required"
        {
            return Err(invalid("unsupported SSH HASSH source structure"));
        }
        let roots = owner(catalogue, &rule.target_object)?;
        let hashes = owner(catalogue, &rule.fingerprint.metadata_object)?;
        let unmapped = owner(catalogue, &rule.fingerprint.unmapped_object)?;
        for (path, kind) in rule.targets() {
            let authority = match rule.owner(path) {
                Some(name) if name == rule.target_object => &roots,
                Some(name) if name == rule.fingerprint.metadata_object => &hashes,
                Some(name) if name == rule.fingerprint.unmapped_object => &unmapped,
                _ => return Err(invalid("missing declared HASSH target owner")),
            };
            if ecs.fields.contains_key(path)
                || !authority
                    .fields
                    .iter()
                    .any(|field| field.path == path && field.kind == kind && !field.deprecated)
            {
                return Err(invalid("HASSH target owner lacks the current typed field"));
            }
        }
        let mut prepared = Self::compile_reported_members(&rule.fingerprint, source)?;
        let prefix = format!("{}.fingerprint", rule.source_field);
        prepared.paths = std::array::from_fn(|i| {
            if i == 0 {
                prefix.clone()
            } else {
                format!("{prefix}.{}", MEMBERS[i - 1])
            }
        });
        Ok(prepared)
    }

    pub(super) fn read<'a>(
        &self,
        source: Option<RawNode<'a>>,
    ) -> Result<Option<Reported<'a>>, &str> {
        let Some(source) = source else {
            return if self.required {
                Err(&self.paths[0])
            } else {
                Ok(None)
            };
        };
        if source.kind() != Kind::Object
            || source
                .members()
                .is_none_or(|mut members| members.any(|(key, _)| !MEMBERS.contains(&key)))
        {
            return Err(&self.paths[0]);
        }
        let value = source
            .get("value")
            .filter(|v| v.string().is_some())
            .ok_or(self.paths[1].as_str())?;
        let pair = |index: usize| -> Result<Pair<'a>, &str> {
            let member = 1 + index * 2;
            let id_path = self.paths[member + 1].as_str();
            let label_path = self.paths[member + 2].as_str();
            let original = source.get(MEMBERS[member]);
            let code = original
                .map(|v| v.number().and_then(|n| n.as_u64()).ok_or(id_path))
                .transpose()?;
            // Check missing/unknown IDs before attributing any caption mismatch.
            self.pairs[index]
                .check_pair(code, None)
                .map_err(|_| id_path)?;
            let label = source.get(MEMBERS[member + 1]);
            let text = label.map(|v| v.string().ok_or(label_path)).transpose()?;
            self.pairs[index]
                .check_pair(code, text)
                .map_err(|_| label_path)?;
            Ok(Pair {
                code,
                original,
                label,
            })
        };
        Ok(Some(Reported {
            value,
            pairs: [pair(0)?, pair(1)?, pair(2)?],
        }))
    }
}

pub(super) fn check_target(r: &RawFingerprintRule, plan: &ValidationPlan) -> Result<(), Error> {
    let targets = std::iter::once((r.target_path.as_str(), "keyword"))
        .chain(r.components().into_iter().flat_map(|(_, _, c)| c.targets()));
    for (path, kind) in targets {
        if !plan.singleton_scalar(path, kind != "long") {
            return Err(invalid(
                "fingerprint targets require scalar parents and leaves on every route",
            ));
        }
    }
    for (id, label, c) in r.components() {
        enumeration::check_route_values(&enumeration_rule(r, id, label, c), plan)?;
    }
    Ok(())
}
