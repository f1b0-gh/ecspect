//! Optional scalar children constructed with their complete source-owned parent.
use super::*;
use crate::{
    catalogue::Catalogue,
    conversion::{EnumerationRule, enumeration},
    ecs::EcsReference,
    model::Definition,
    raw_document::{Kind, RawNode},
};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecordSingleton {
    pub source_field: String,
    pub source_object: String,
    pub target_owner: String,
    pub reference: String,
    pub fields: Vec<RecordField>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enumerations: Vec<EnumerationRule>,
}

impl RecordSingleton {
    pub(crate) fn source_fields(&self) -> impl Iterator<Item = &str> {
        self.fields.iter().map(|f| f.source.as_str()).chain(
            self.enumerations
                .iter()
                .flat_map(|e| [e.source_field.as_str(), e.source_label_field.as_str()]),
        )
    }
    fn leaf<'a>(&self, target: &'a str) -> Result<&'a str, Error> {
        target
            .strip_prefix(&self.target_owner)
            .and_then(|p| p.strip_prefix('.'))
            .filter(|p| name(p))
            .ok_or_else(|| invalid("singleton target must be a direct child"))
    }
    pub(super) fn check(&self) -> Result<(), Error> {
        if !name(&self.source_field)
            || !name(&self.source_object)
            || !name(&self.reference)
            || !path(&self.target_owner)
            || self.fields.len() > 32
            || self.enumerations.len() > 8
            || self.fields.len() + self.enumerations.len() == 0
        {
            return Err(invalid("invalid or unbounded owned singleton"));
        }
        let mut sources = BTreeSet::new();
        for s in self.source_fields() {
            if !name(s) || !sources.insert(s) {
                return Err(invalid("duplicate singleton source writer"));
            }
        }
        let mut targets = BTreeSet::new();
        for f in &self.fields {
            if !name(&f.target)
                || !f.source_encoding.valid()
                || matches!(
                    f.source_encoding,
                    ObjectTextSourceEncoding::JsonValue { .. }
                        | ObjectTextSourceEncoding::TextArray
                )
                || !targets.insert(f.target.as_str())
            {
                return Err(invalid("invalid singleton text target"));
            }
        }
        for e in &self.enumerations {
            if e.native_detail.is_some()
                || !e.target_validation.is_all_contexts()
                || !bounded_text(&e.meaning)
                || e.known_values.is_empty()
                || e.known_values.len() > 256
            {
                return Err(invalid("bounded direct singleton enumeration required"));
            }
            let mut ids = BTreeSet::new();
            let mut values = BTreeSet::new();
            for v in &e.known_values {
                if v.source_id == 99
                    || !ids.insert(v.source_id)
                    || !name(&v.target_value)
                    || !values.insert(v.target_value.as_str())
                {
                    return Err(invalid("invalid or duplicate singleton enum value"));
                }
            }
            for target in [
                &e.target_path,
                &e.target_label_path,
                &e.target_unmapped_path,
            ] {
                if !targets.insert(self.leaf(target)?) {
                    return Err(invalid("duplicate singleton target writer"));
                }
            }
        }
        Ok(())
    }
}

pub(super) struct Prepared {
    selector: SourceObjectSelector,
    fields: Vec<object_text::Prepared>,
    enums: Vec<enumeration::Prepared>,
    required: BTreeSet<String>,
    alternatives: BTreeSet<String>,
}
impl Prepared {
    pub(super) fn compile(
        child: &RecordSingleton,
        parent: &str,
        source: &Value,
        class: &str,
        catalogue: &Catalogue,
        ecs: &EcsReference,
    ) -> Result<Self, Error> {
        child.check()?;
        let path = [parent, child.source_field.as_str()];
        let selector = SourceObjectSelector::from_reference(source, class, &path)?;
        if !selector.is_singleton() || selector.object_type() != child.source_object {
            return Err(invalid("owned singleton requires a scalar source child"));
        }
        let object = &source["objects"][&child.source_object];
        let attrs = object["attributes"]
            .as_object()
            .ok_or_else(|| invalid("singleton source attributes missing"))?;
        let selected: BTreeSet<_> = child.source_fields().collect();
        let mut required = BTreeSet::new();
        for (key, attr) in attrs {
            if attr["requirement"] == "required" {
                required.insert(key.clone());
            }
        }
        let mut alternatives = BTreeSet::new();
        if let Some(constraints) = object.get("constraints") {
            let constraints = constraints
                .as_object()
                .ok_or_else(|| invalid("singleton source constraints malformed"))?;
            for (kind, value) in constraints {
                if kind != "at_least_one" {
                    return Err(invalid("unsupported singleton source constraint"));
                }
                let values = value
                    .as_array()
                    .filter(|v| !v.is_empty() && v.len() <= 64)
                    .ok_or_else(|| invalid("bounded singleton source alternatives required"))?;
                for value in values {
                    let name = value
                        .as_str()
                        .ok_or_else(|| invalid("singleton alternative must be a field name"))?;
                    if !alternatives.insert(name.to_owned()) {
                        return Err(invalid("duplicate singleton alternative"));
                    }
                }
            }
        }
        if required.len() > 64
            || required
                .iter()
                .chain(&alternatives)
                .any(|s| !selected.contains(s.as_str()))
        {
            return Err(invalid(
                "all constrained singleton members require compiled projections",
            ));
        }
        for field in &selected {
            let attr = attrs
                .get(*field)
                .ok_or_else(|| invalid("unknown singleton source member"))?;
            if !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                || !matches!(
                    attr["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                )
            {
                return Err(invalid(
                    "singleton members require scalar explicit source presence",
                ));
            }
        }
        let mut fields: Vec<object_text::Prepared> = child
            .fields
            .iter()
            .map(|f| {
                object_text::Prepared::compile_field(
                    &path,
                    &child.source_object,
                    &f.source,
                    f.source_encoding,
                    source,
                    class,
                )
            })
            .collect::<Result<_, _>>()?;
        let mut enums = Vec::new();
        for e in &child.enumerations {
            // Compile a label reader even without copied text fields: its path
            // validates required source ancestors before optional selection.
            fields.push(object_text::Prepared::compile_field(
                &path,
                &child.source_object,
                &e.source_label_field,
                ObjectTextSourceEncoding::Text,
                source,
                class,
            )?);
            let owner = match catalogue.typed_definition(&e.target_object)? {
                Definition::NativeObject(v) | Definition::ExtensionObject(v) => v,
                _ => return Err(invalid("singleton enum owner must be a native object")),
            };
            for (field, kind) in [
                (&e.target_path, "keyword"),
                (&e.target_label_path, "keyword"),
                (&e.target_unmapped_path, "long"),
            ] {
                if ecs.fields.contains_key(field)
                    || !owner
                        .fields
                        .iter()
                        .any(|f| &f.path == field && f.kind == kind && !f.deprecated)
                {
                    return Err(invalid(
                        "singleton enum requires current typed native owner leaves",
                    ));
                }
            }
            enums.push(enumeration::Prepared::compile_object(
                e, attrs, &owner, ecs,
            )?);
        }
        Ok(Self {
            selector,
            fields,
            enums,
            required,
            alternatives,
        })
    }

    pub(super) fn check_target(
        child: &RecordSingleton,
        parent: &RecordParent,
        plan: &ValidationPlan,
    ) -> Result<(), Error> {
        array_target(plan, &child.target_owner)?;
        if !plan.occurrence_scalar(
            &format!("{}.{}", parent.target_owner, child.reference),
            true,
        ) {
            return Err(invalid(
                "singleton parent reference must be current scalar text",
            ));
        }
        for f in &child.fields {
            if !plan.occurrence_scalar(&format!("{}.{}", child.target_owner, f.target), true) {
                return Err(invalid("singleton output must be current scalar text"));
            }
        }
        for e in &child.enumerations {
            for (field, text) in [
                (&e.target_path, true),
                (&e.target_label_path, true),
                (&e.target_unmapped_path, false),
            ] {
                if !plan.occurrence_scalar(field, text) {
                    return Err(invalid("singleton enum leaf type or presence differs"));
                }
            }
        }
        Ok(())
    }

    pub(super) fn build(
        &self,
        child: &RecordSingleton,
        source: &RawDocument<'_>,
        target_pointer: &str,
        reference_pointer: String,
        report: &mut RecordGroupResult,
    ) -> Result<Option<Value>, Refusal> {
        for field in &self.fields {
            field
                .validate(source.root())
                .map_err(|_| Refusal::SourceValue)?;
        }
        let selected = self
            .selector
            .select(source)
            .map_err(|_| Refusal::SourceValue)?;
        report.source_absent.extend(selected.absent);
        if selected.occurrences.len() > 1 {
            return Err(Refusal::SourceValue);
        }
        let Some(item) = selected.occurrences.first() else {
            return Ok(None);
        };
        if item.value.kind() != Kind::Object
            || self.required.iter().any(|s| item.value.get(s).is_none())
            || !self.alternatives.is_empty()
                && !self
                    .alternatives
                    .iter()
                    .any(|s| item.value.get(s).is_some())
        {
            return Err(Refusal::SourceValue);
        }
        let mut values = Map::new();
        let mut fields = Vec::new();
        let mut put =
            |source_field: &str, target_field: &str, value: Option<Value>, effect: Effect| {
                let present = value.is_some();
                if let Some(value) = value {
                    values.insert(target_field.to_owned(), value);
                }
                fields.push(RecordFieldResult {
                    source_pointer: format!("{}/{}", item.pointer, source_field),
                    target_pointer: format!("{target_pointer}/{target_field}"),
                    effect: if present { effect } else { Effect::Absent },
                });
            };
        for f in &child.fields {
            let value = item
                .value
                .get(&f.source)
                .map(|n| {
                    match f.source_encoding {
                        ObjectTextSourceEncoding::Text => n.string().map(str::to_owned),
                        ObjectTextSourceEncoding::JsonValue { .. }
                        | ObjectTextSourceEncoding::TextArray => None,
                        ObjectTextSourceEncoding::IntegerDecimal { max_bytes } => {
                            n.number().and_then(|n| n.integer_text(max_bytes))
                        }
                    }
                    .map(Value::String)
                    .ok_or(Refusal::SourceValue)
                })
                .transpose()?;
            put(
                &f.source,
                &f.target,
                value,
                if f.source_encoding.is_text() {
                    Effect::Copy
                } else {
                    Effect::Map
                },
            );
        }
        for (rule, prepared) in child.enumerations.iter().zip(&self.enums) {
            let id_node = item.value.get(&rule.source_field);
            let label_node = item.value.get(&rule.source_label_field);
            let id = id_node.and_then(|n| n.number()).and_then(|n| n.as_u64());
            let label = label_node.and_then(RawNode::string);
            if id_node.is_some() && id.is_none() || label_node.is_some() && label.is_none() {
                return Err(Refusal::SourceValue);
            }
            prepared.check_pair(id, label)?;
            let known = id.and_then(|id| rule.known_values.iter().find(|v| v.source_id == id));
            for (source_field, target, value, effect) in [
                (
                    &rule.source_field,
                    &rule.target_path,
                    known.map(|v| Value::String(v.target_value.clone())),
                    Effect::Map,
                ),
                (
                    &rule.source_label_field,
                    &rule.target_label_path,
                    label.map(|v| Value::String(v.into())),
                    Effect::Copy,
                ),
                (
                    &rule.source_field,
                    &rule.target_unmapped_path,
                    id.filter(|id| rule.is_unmapped(*id)).map(Value::from),
                    Effect::Copy,
                ),
            ] {
                let leaf = child.leaf(target).map_err(|_| Refusal::Representation)?;
                put(source_field, leaf, value, effect);
            }
        }
        let selected: BTreeSet<_> = child.source_fields().collect();
        if let Some(members) = item.value.members() {
            for (key, _) in members {
                if !selected.contains(key) {
                    report.unconverted_source_paths.push(format!(
                        "{}/{}",
                        item.pointer,
                        key.replace('~', "~0").replace('/', "~1")
                    ));
                }
            }
        }
        report.singletons.push(CreatedRecord {
            source_pointer: item.pointer.clone(),
            target_pointer: target_pointer.into(),
            reference_pointer: Some(reference_pointer),
            fields,
        });
        Ok(Some(Value::Object(values)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{env, path::PathBuf};

    fn child() -> Result<RecordSingleton, Error> {
        Ok(serde_json::from_value(json!({
            "source_field":"signature","source_object":"tsig",
            "target_owner":"ecspect.target.dns_tsig","reference":"tsig_ref","fields":[],
            "enumerations":[{
                "source_field":"error_id","source_label_field":"error",
                "target_path":"ecspect.target.dns_tsig.error",
                "target_label_path":"ecspect.target.dns_tsig.error_label",
                "target_unmapped_path":"ecspect.target.dns_tsig.unmapped_error_code",
                "target_object":"objects/extensions/dns_tsig",
                "known_values":[{"source_id":0,"target_value":"no_error"},
                    {"source_id":16,"target_value":"bad_signature"},
                    {"source_id":17,"target_value":"bad_key"},{"source_id":18,"target_value":"bad_time"}],
                "require_other_label":true,"meaning":"Fixture-local finite signature error projection."
            }]
        }))?)
    }

    fn source_reference(presence: &str) -> Value {
        // Synthetic traversal/presence fixture, not additional correspondence credit.
        json!({"classes":{"test":{"uid":4003,"attributes":{
        "parent":{"type":"object_t","object_type":"section","requirement":"optional"}}}},
        "objects":{
            "section":{"attributes":{"signature":{"type":"object_t","object_type":"tsig","requirement":presence}}},
            "tsig":{"attributes":{
                "error_id":{"type":"integer_t","requirement":"recommended","sibling":"error",
                    "enum":{"0":{"caption":"NoError"},"16":{"caption":"BADSIG"},"17":{"caption":"BADKEY"},"18":{"caption":"BADTIME"},"99":{"caption":"Other"}}},
                "error":{"type":"string_t","requirement":"optional"}},
                "constraints":{"at_least_one":["error_id"]}}
        }})
    }

    fn report() -> RecordGroupResult {
        RecordGroupResult {
            group_id: "test".into(),
            effect: Effect::Absent,
            records: vec![],
            singletons: vec![],
            parents: vec![],
            targets: vec![],
            source_absent: vec![],
            source_empty_collections: vec![],
            unconverted_source_paths: vec![],
        }
    }

    #[test]
    fn enum_only_singleton_honors_required_source_child_without_text_fields() -> Result<(), Error> {
        let root = env::var_os("ECSPECT_DNS_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let catalogue = Catalogue::load(&root)?;
        let ecs = EcsReference::load()?;
        let child = child()?;
        for presence in ["required", "recommended", "optional"] {
            let plan = Prepared::compile(
                &child,
                "parent",
                &source_reference(presence),
                "test",
                &catalogue,
                &ecs,
            )?;
            let valid =
                RawDocument::parse(br#"{"class_uid":4003,"parent":{"signature":{"error_id":0}}}"#)?;
            let built = plan
                .build(
                    &child,
                    &valid,
                    "/ecspect/target/dns_tsig/0",
                    "/sections/0/tsig_ref".into(),
                    &mut report(),
                )
                .map_err(|e| invalid(format!("valid enum-only singleton: {e:?}")))?;
            assert_eq!(built, Some(json!({"error":"no_error"})));
            let missing = RawDocument::parse(br#"{"class_uid":4003,"parent":{}}"#)?;
            let result = plan.build(
                &child,
                &missing,
                "/ecspect/target/dns_tsig/0",
                "/sections/0/tsig_ref".into(),
                &mut report(),
            );
            if presence == "required" {
                assert!(
                    matches!(result, Err(Refusal::SourceValue)),
                    "required enum-only child was treated as absent"
                );
            } else {
                assert_eq!(
                    result.map_err(|e| invalid(format!("optional absence: {e:?}")))?,
                    None
                );
            }
        }
        Ok(())
    }

    #[test]
    fn singleton_declaration_rejects_duplicate_unbounded_or_outside_owner_writers()
    -> Result<(), Error> {
        let good = serde_json::to_value(child()?)?;
        child()?.check()?;
        let mut cases = Vec::new();
        let mut bad = good.clone();
        bad["enumerations"][0]["known_values"][1]["source_id"] = json!(0);
        cases.push(bad);
        let mut bad = good.clone();
        bad["enumerations"][0]["known_values"][0]["source_id"] = json!(99);
        cases.push(bad);
        let mut bad = good.clone();
        bad["enumerations"][0]["target_label_path"] = json!("ecspect.target.other.error_label");
        cases.push(bad);
        let mut bad = good.clone();
        bad["enumerations"][0]["target_label_path"] = bad["enumerations"][0]["target_path"].clone();
        cases.push(bad);
        let mut bad = good.clone();
        bad["enumerations"][0]["source_label_field"] = json!("error_id");
        cases.push(bad);
        let mut bad = good.clone();
        bad["enumerations"] = json!(vec![good["enumerations"][0].clone(); 9]);
        cases.push(bad);
        let mut bad = good;
        bad["fields"] = json!([{ "source":"error_id","target":"copied"}]);
        cases.push(bad);
        for value in cases {
            assert!(
                serde_json::from_value::<RecordSingleton>(value)?
                    .check()
                    .is_err()
            );
        }
        Ok(())
    }
}
