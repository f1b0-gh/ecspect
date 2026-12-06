//! Typed members of one newly constructed record; scalar children keep their own presence rules.
use super::*;
use crate::{conversion::ObjectTextSourceEncoding, raw_document::RawNode};

#[derive(Clone, Copy)]
pub(super) enum MemberEncoding {
    Text(ObjectTextSourceEncoding),
    Integer,
    Port,
    Boolean,
    Timestamp,
    Datetime,
    EnumerationCode,
    EnumerationLabel,
}

/// Explicitly choose whether source alternatives are all projected or only validated.
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum PresenceCoverage {
    #[default]
    ProjectAll,
    ValidateSource,
}

pub(super) struct Prepared {
    owners: BTreeMap<String, super::super::source_presence::Plan>,
}

/// Two sibling leaves of a scoped source object. A missing optional parent
/// has no leaves, while an observed scalar or array cannot impersonate it.
pub(super) struct SourcePair {
    parent: Option<String>,
    members: [String; 2],
}

impl SourcePair {
    pub(super) fn parse(sources: [&str; 2]) -> Result<Self, Error> {
        let [(parent, first), (other_parent, second)] =
            sources.map(|source| source.rsplit_once('.').unwrap_or(("", source)));
        if parent != other_parent {
            return Err(invalid("paired members must share one source object"));
        }
        Ok(Self {
            parent: (!parent.is_empty()).then(|| parent.to_owned()),
            members: [first.to_owned(), second.to_owned()],
        })
    }

    pub(super) fn object<'a>(
        &self,
        reference: &'a Value,
        record: &'a str,
    ) -> Result<&'a str, Error> {
        match &self.parent {
            None => Ok(record),
            Some(parent) => {
                let attribute = attribute(reference, record, parent)?;
                if attribute["type"] != "object_t"
                    || !matches!(attribute.get("is_array"), None | Some(Value::Bool(false)))
                {
                    return Err(invalid(
                        "paired member owner must be a scalar source object",
                    ));
                }
                attribute["object_type"]
                    .as_str()
                    .ok_or_else(|| invalid("paired member owner type missing"))
            }
        }
    }

    pub(super) fn members(&self) -> [&str; 2] {
        self.members.each_ref().map(String::as_str)
    }

    pub(super) fn node<'a>(&self, record: RawNode<'a>) -> Result<Option<RawNode<'a>>, Refusal> {
        let owner = match &self.parent {
            Some(parent) => lookup(record, parent)?,
            None => Some(record),
        };
        if owner.is_some_and(|node| node.kind() != Kind::Object) {
            return Err(Refusal::SourceValue);
        }
        Ok(owner)
    }
}

pub(super) fn attribute<'a>(
    reference: &'a Value,
    record: &str,
    member: &str,
) -> Result<&'a Value, Error> {
    let mut owner = &reference["objects"][record];
    let mut parts = member.split('.').peekable();
    while let Some(name) = parts.next() {
        let attr = owner["attributes"]
            .get(name)
            .ok_or_else(|| invalid("record source member missing"))?;
        if parts.peek().is_none() {
            return Ok(attr);
        }
        if attr["type"] != "object_t"
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        {
            return Err(invalid("record member ancestry requires scalar objects"));
        }
        let child = attr["object_type"]
            .as_str()
            .ok_or_else(|| invalid("record member owner missing"))?;
        owner = &reference["objects"][child];
    }
    Err(invalid("empty record member path"))
}

fn covered(members: &[&str], path: &str) -> bool {
    members.iter().any(|s| {
        let s = *s;
        s == path
            || s.strip_prefix(path)
                .is_some_and(|rest| rest.starts_with('.'))
    })
}

pub(super) fn require_members(
    members: &[&str],
    object: &Value,
    prefix: &str,
    coverage: PresenceCoverage,
) -> Result<(), Error> {
    let attrs = object["attributes"]
        .as_object()
        .ok_or_else(|| invalid("record member owner missing"))?;
    for (name, attr) in attrs {
        if attr["requirement"] == "required" && !covered(members, &format!("{prefix}{name}")) {
            return Err(invalid("every required child member requires a projection"));
        }
    }
    if matches!(coverage, PresenceCoverage::ProjectAll)
        && let Some(alternatives) = object["constraints"]["at_least_one"].as_array()
    {
        for field in alternatives {
            let field = field
                .as_str()
                .ok_or_else(|| invalid("child presence member must be text"))?;
            if !covered(members, &format!("{prefix}{field}")) {
                return Err(invalid(
                    "every child presence alternative requires a projection",
                ));
            }
        }
    }
    Ok(())
}

impl Prepared {
    pub(super) fn compile(
        g: &AnchoredRecordGroup,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        Self::compile_members(
            &g.fields,
            &g.source_record,
            &g.source_path(),
            &g.source_members().collect::<Vec<_>>(),
            reference,
            class,
        )
    }
    pub(super) fn compile_members(
        fields: &[RecordField],
        record: &str,
        source_path: &str,
        members: &[&str],
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        Self::compile_members_and_scalars(
            fields,
            &[],
            record,
            source_path,
            (members, PresenceCoverage::ProjectAll),
            reference,
            class,
        )
    }
    pub(super) fn compile_members_and_scalars<'a>(
        fields: impl IntoIterator<Item = &'a RecordField>,
        scalars: &[(&str, MemberEncoding)],
        record: &str,
        source_path: &str,
        coverage: (&[&str], PresenceCoverage),
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        let (members, root_presence) = coverage;
        let mut owners = BTreeMap::new();
        require_members(members, &reference["objects"][record], "", root_presence)?;
        for (source, encoding) in fields
            .into_iter()
            .map(|f| (f.source.as_str(), MemberEncoding::Text(f.source_encoding)))
            .chain(scalars.iter().copied())
        {
            let mut object = record;
            let mut path = source_path.to_owned();
            let mut relative = String::new();
            let parts: Vec<_> = source.split('.').collect();
            let (leaf, parents) = parts
                .split_last()
                .ok_or_else(|| invalid("record field missing"))?;
            for name in parents {
                let attr = &reference["objects"][object]["attributes"][*name];
                if attr["type"] != "object_t"
                    || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                    || attr.get("enum").is_some()
                    || !matches!(
                        attr["requirement"].as_str(),
                        Some("required" | "recommended" | "optional")
                    )
                {
                    return Err(invalid(
                        "record member ancestry requires declared scalar objects",
                    ));
                }
                object = attr["object_type"]
                    .as_str()
                    .ok_or_else(|| invalid("record child type missing"))?;
                path.push('.');
                path.push_str(name);
                if !relative.is_empty() {
                    relative.push('.');
                }
                relative.push_str(name);
                if !owners.contains_key(&relative) {
                    require_members(
                        members,
                        &reference["objects"][object],
                        &format!("{relative}."),
                        PresenceCoverage::ProjectAll,
                    )?;
                    owners.insert(
                        relative.clone(),
                        super::super::source_presence::Plan::compile_with_record_domains(
                            reference, object,
                        )?,
                    );
                }
            }
            let path = path.split('.').collect::<Vec<_>>();
            if let MemberEncoding::Text(encoding) = encoding {
                super::super::object_text::check_source_field(
                    &path, object, leaf, encoding, reference, class,
                )?;
            } else {
                let selector = SourceObjectSelector::from_reference(reference, class, &path)?;
                let attr = &reference["objects"][object]["attributes"][*leaf];
                if selector.object_type() != object
                    || !match encoding {
                        MemberEncoding::Integer => {
                            matches!(attr["type"].as_str(), Some("integer_t" | "long_t"))
                        }
                        MemberEncoding::Port => attr["type"] == "port_t",
                        MemberEncoding::Boolean => attr["type"] == "boolean_t",
                        MemberEncoding::Timestamp => attr["type"] == "timestamp_t",
                        MemberEncoding::Datetime => attr["type"] == "datetime_t",
                        MemberEncoding::EnumerationCode => attr["type"] == "integer_t",
                        MemberEncoding::EnumerationLabel => attr["type"] == "string_t",
                        MemberEncoding::Text(_) => false,
                    }
                    || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                    || attr.get("enum").is_some()
                        != matches!(encoding, MemberEncoding::EnumerationCode)
                    || !matches!(
                        attr["requirement"].as_str(),
                        Some("required" | "recommended" | "optional")
                    )
                {
                    return Err(invalid(match encoding {
                        MemberEncoding::Boolean => {
                            "linked boolean requires a declared scalar boolean with explicit presence"
                        }
                        MemberEncoding::Timestamp | MemberEncoding::Datetime => {
                            "linked timestamps require declared scalar temporal members"
                        }
                        MemberEncoding::EnumerationCode | MemberEncoding::EnumerationLabel => {
                            "linked enumerations require declared scalar enum siblings"
                        }
                        _ => {
                            "linked integer requires a declared scalar integer with explicit presence"
                        }
                    }));
                }
            }
        }
        Ok(Self { owners })
    }

    pub(super) fn build(
        &self,
        g: &AnchoredRecordGroup,
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        self.build_fields(&g.fields, record, pointers, output, budget)
    }
    pub(super) fn build_fields(
        &self,
        fields: &[RecordField],
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        for (path, presence) in &self.owners {
            if let Some(owner) = lookup(record, path)? {
                presence.validate(owner).map_err(|_| Refusal::SourceValue)?;
            }
        }
        let (sp, tp) = pointers;
        let (values, pairs) = output;
        for field in fields {
            let Some(value) = lookup(record, &field.source)? else {
                continue;
            };
            charge(
                budget,
                sp.len() + tp.len() + field.source.len() + field.target.len() * 2 + 64,
            )?;
            let value = match field.source_encoding {
                ObjectTextSourceEncoding::Text => {
                    let text = value.string().ok_or(Refusal::SourceValue)?;
                    charge(budget, text.len())?;
                    Value::String(text.into())
                }
                ObjectTextSourceEncoding::TextArray => {
                    let mut array = Vec::new();
                    for (index, item) in value.items().ok_or(Refusal::SourceValue)?.enumerate() {
                        if index >= 4096 {
                            return Err(Refusal::OutputLimit);
                        }
                        let text = item.string().ok_or(Refusal::SourceValue)?;
                        charge(budget, text.len() + 64)?;
                        array.push(Value::String(text.into()));
                    }
                    Value::Array(array)
                }
                ObjectTextSourceEncoding::JsonValue {
                    max_bytes,
                    object_only,
                } => {
                    if object_only && value.kind() != Kind::Object {
                        return Err(Refusal::SourceValue);
                    }
                    let compact =
                        super::super::projection::compact_json(value, max_bytes.min(*budget))
                            .map_err(|_| Refusal::SourceValue)?
                            .ok_or(Refusal::OutputLimit)?;
                    charge(budget, compact.len())?;
                    Value::String(compact)
                }
                ObjectTextSourceEncoding::IntegerDecimal { .. } => {
                    return Err(Refusal::Representation);
                }
            };
            values.insert(field.target.clone(), value);
            pairs.push(RecordPair {
                source: format!("{sp}/{}", field.source.replace('.', "/")),
                target: format!("{tp}/{}", field.target.replace('.', "/")),
            });
        }
        Ok(())
    }
}

pub(super) struct ScopedTimestamp {
    scope: SourcePair,
    values: crate::conversion::record_groups::timestamps::Prepared,
}

impl ScopedTimestamp {
    pub(super) fn compile(
        pair: &crate::conversion::RecordTimestamp,
        reference: &Value,
        object: &str,
    ) -> Result<Self, Error> {
        let scope = SourcePair::parse(pair.sources())?;
        let owner = scope.object(reference, object)?;
        let values = crate::conversion::record_groups::timestamps::Prepared::compile_sources(
            scope.members(),
            reference,
            owner,
        )?;
        Ok(Self { scope, values })
    }

    pub(super) fn write(
        &self,
        pair: &crate::conversion::RecordTimestamp,
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let Some(owner) = self.scope.node(record)? else {
            return Ok(());
        };
        charge(
            budget,
            pair.target_millis.len() + pair.target_datetime.len() + 256,
        )?;
        let supplied = self.values.supplied(self.scope.members(), owner)?;
        let (values, pairs) = output;
        for ((source, target), value) in
            pair.sources().into_iter().zip(pair.targets()).zip(supplied)
        {
            if let Some(value) = value {
                values.insert(target.to_owned(), value);
                linked::identity::add_pair(source, target, pointers, pairs, budget)?;
            }
        }
        Ok(())
    }
}

pub(super) fn write_boolean(
    field: &AnchoredLinkedBoolean,
    record: RawNode<'_>,
    pointers: (&str, &str),
    output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
    budget: &mut usize,
) -> Result<(), Refusal> {
    if let Some(value) = lookup(record, &field.source)? {
        let (values, pairs) = output;
        let flag = value.boolean().ok_or(Refusal::SourceValue)?;
        charge(budget, field.target.len() + 16)?;
        values.insert(field.target.clone(), Value::Bool(flag));
        linked::identity::add_pair(&field.source, &field.target, pointers, pairs, budget)?;
    }
    Ok(())
}

pub(super) fn lookup<'a>(
    mut node: RawNode<'a>,
    path: &str,
) -> Result<Option<RawNode<'a>>, Refusal> {
    for part in path.split('.') {
        if node.kind() != Kind::Object {
            return Err(Refusal::SourceValue);
        }
        let Some(value) = node.get(part) else {
            return Ok(None);
        };
        node = value;
    }
    Ok(Some(node))
}

pub(super) fn unconverted(
    g: &AnchoredRecordGroup,
    node: RawNode<'_>,
    relative: &str,
    pointer: &str,
    output: &mut Vec<String>,
    budget: &mut usize,
) -> Result<(), Refusal> {
    unconverted_members(
        &g.source_members().collect::<Vec<_>>(),
        node,
        relative,
        pointer,
        output,
        budget,
    )
}
pub(super) fn unconverted_members(
    members: &[&str],
    node: RawNode<'_>,
    relative: &str,
    pointer: &str,
    output: &mut Vec<String>,
    budget: &mut usize,
) -> Result<(), Refusal> {
    for (key, value) in node.members().ok_or(Refusal::SourceValue)? {
        // A dot in an input object key is literal, never an implicit nested member.
        charge(budget, relative.len() + key.len() + 32)?;
        let path = if relative.is_empty() {
            key.to_owned()
        } else {
            format!("{relative}.{key}")
        };
        if !key.contains('.') && members.iter().any(|f| *f == path) {
            continue;
        }
        charge(budget, pointer.len() + key.len().saturating_mul(2) + 32)?;
        let child = format!("{pointer}/{}", key.replace('~', "~0").replace('/', "~1"));
        if !key.contains('.') && covered(members, &path) {
            unconverted_members(members, value, &path, &child, output, budget)?;
        } else {
            output.push(child);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn fixture() -> Result<(AnchoredRecordGroup, Value), Error> {
        let mut d: Value = serde_json::from_str(include_str!(
            "../../../../../fixtures/conversion/email-classification/declaration.json"
        ))?;
        d["anchored_record_groups"][0]["fields"] = json!([
            {"source":"classifier_details.name","target":"classifier_name"},
            {"source":"classifier_details.type","target":"classifier_type"},
            {"source":"classifier_details.uid","target":"classifier_uid"},
            {"source":"status_details","target":"status_details","source_encoding":{"kind":"text_array"}}
        ]);
        let g = serde_json::from_value(d["anchored_record_groups"][0].clone())?;
        let mut r: Value = serde_json::from_str(include_str!(
            "../../../../../fixtures/conversion/email-classification/source-presence.json"
        ))?;
        r["classes"] = json!({"email_activity":{"uid":4009,"attributes":{"email":{"type":"object_t","object_type":"email","requirement":"required"}}}});
        Ok((g, r))
    }
    #[test]
    fn nested_members_require_scalar_source_owners_and_all_required_projections()
    -> Result<(), Error> {
        let (g, r) = fixture()?;
        g.check()?;
        Prepared::compile(&g, &r, "email_activity")?;
        for (pointer, value) in [
            (
                "/objects/data_classification/attributes/classifier_details/is_array",
                json!(true),
            ),
            (
                "/objects/data_classification/attributes/classifier_details/type",
                json!("string_t"),
            ),
            (
                "/objects/data_classification/attributes/status_details/is_array",
                json!(false),
            ),
            (
                "/objects/classifier_details/attributes/name/type",
                json!("integer_t"),
            ),
            (
                "/objects/classifier_details/attributes/uid/is_array",
                json!(true),
            ),
        ] {
            let mut changed = r.clone();
            let (parent, key) = pointer.rsplit_once('/').ok_or_else(|| invalid("pointer"))?;
            changed
                .pointer_mut(parent)
                .ok_or_else(|| invalid("fixture parent"))?[key] = value;
            assert!(
                Prepared::compile(&g, &changed, "email_activity").is_err(),
                "{pointer}"
            );
        }
        let (mut missing, r) = fixture()?;
        missing
            .fields
            .retain(|f| f.source != "classifier_details.type");
        assert!(Prepared::compile(&missing, &r, "email_activity").is_err());
        let (mut overlapping, _) = fixture()?;
        overlapping.fields.push(RecordField {
            source: "classifier_details".into(),
            target: "job_uid".into(),
            source_encoding: ObjectTextSourceEncoding::Text,
        });
        assert!(overlapping.check().is_err());
        Ok(())
    }
    #[test]
    fn unknown_child_paths_are_reported_without_interpreting_literal_dots() -> Result<(), Error> {
        let (g, r) = fixture()?;
        let plan = Prepared::compile(&g, &r, "email_activity")?;
        let raw = RawDocument::parse(br#"{"category_id":1,"classifier_details":{"type":"A","nested.extra":2},"classifier_details.name":"literal"}"#)?;
        let mut values = Map::new();
        let mut pairs = Vec::new();
        let mut budget = BUDGET;
        plan.build(
            &g,
            raw.root(),
            ("/s", "/t"),
            (&mut values, &mut pairs),
            &mut budget,
        )
        .map_err(|_| invalid("build refused"))?;
        assert_eq!(
            values,
            Map::from_iter([("classifier_type".into(), json!("A"))])
        );
        let mut unknown = Vec::new();
        unconverted(&g, raw.root(), "", "/s", &mut unknown, &mut budget)
            .map_err(|_| invalid("unknown refused"))?;
        assert_eq!(
            unknown,
            vec![
                "/s/classifier_details/nested.extra",
                "/s/classifier_details.name"
            ]
        );
        let bad = RawDocument::parse(br#"{"classifier_details":{"name":"no type"}}"#)?;
        assert!(matches!(
            plan.build(
                &g,
                bad.root(),
                ("/s", "/t"),
                (&mut values, &mut pairs),
                &mut budget
            ),
            Err(Refusal::SourceValue)
        ));
        Ok(())
    }
}

#[cfg(test)]
mod presence_coverage_tests {
    use super::*;

    #[test]
    fn validated_presence_still_requires_all_required_members() -> Result<(), Error> {
        let object = serde_json::json!({
            "attributes":{
                "required_member":{"requirement":"required"},
                "projected":{"requirement":"optional"},
                "unprojected":{"requirement":"optional"}
            },
            "constraints":{"at_least_one":["projected","unprojected"]}
        });
        let members = ["required_member", "projected"];
        assert!(require_members(&members, &object, "", PresenceCoverage::ProjectAll).is_err());
        require_members(&members, &object, "", PresenceCoverage::ValidateSource)?;
        assert!(
            require_members(
                &["projected"],
                &object,
                "",
                PresenceCoverage::ValidateSource
            )
            .is_err()
        );
        Ok(())
    }
}
