//! Project the complete reported hardware occurrence and its components.
use crate::{Error, conversion::Refusal, raw_document::RawNode};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

const POOL: &str = "/ecspect/target/proxy_hardware";
const MAX_ROWS: usize = 4096;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Encoding {
    Text,
    Uuid,
    Integer,
    Enumeration,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Leaf {
    source: String,
    target: String,
    encoding: Encoding,
    decimal: Option<String>,
    #[serde(default)]
    codes: BTreeSet<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Component {
    source: String,
    object_type: String,
    target: String,
    array: bool,
    fields: Vec<Leaf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Specification {
    source: String,
    object_type: String,
    fields: Vec<Leaf>,
    children: Vec<Component>,
}

#[derive(Default)]
struct Record {
    fields: BTreeMap<String, Leaf>,
    required: BTreeSet<String>,
    one_of: Vec<String>,
}

pub(crate) struct ReportedHardware {
    fields: Record,
    components: BTreeMap<String, (Component, Record)>,
}

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}

fn schema_shape(field: &Value, kind: &str, array: bool) -> bool {
    field["type"] == kind
        && match field.get("is_array") {
            Some(Value::Bool(value)) => *value == array,
            None => !array,
            _ => false,
        }
}

impl Record {
    fn compile(
        leaves: Vec<Leaf>,
        object: &Value,
        children: &BTreeSet<&str>,
    ) -> Result<Self, Error> {
        let attributes = object["attributes"]
            .as_object()
            .ok_or_else(|| invalid("Missing hardware object attributes"))?;
        let mut output = Self::default();
        for leaf in leaves {
            let rule = attributes
                .get(&leaf.source)
                .ok_or_else(|| invalid("Unknown hardware source member"))?;
            let kind = match leaf.encoding {
                Encoding::Text => "string_t",
                Encoding::Uuid => "uuid_t",
                Encoding::Integer | Encoding::Enumeration => "integer_t",
            };
            let pinned_codes = rule
                .get("enum")
                .map(|codes| {
                    codes
                        .as_object()
                        .ok_or_else(|| invalid("Invalid hardware vocabulary"))?
                        .keys()
                        .map(|value| value.parse::<i64>())
                        .collect::<Result<BTreeSet<_>, _>>()
                        .map_err(|_| invalid("Invalid hardware enum code"))
                })
                .transpose()?
                .unwrap_or_default();
            if !schema_shape(rule, kind, false)
                || matches!(leaf.encoding, Encoding::Integer) != leaf.decimal.is_some()
                || matches!(leaf.encoding, Encoding::Enumeration) == pinned_codes.is_empty()
                || leaf.codes != pinned_codes
                || output.fields.insert(leaf.source.clone(), leaf).is_some()
            {
                return Err(invalid(
                    "Hardware field mapping differs from the pinned source",
                ));
            }
        }
        let source_members = output
            .fields
            .keys()
            .map(String::as_str)
            .chain(children.iter().copied())
            .collect::<BTreeSet<_>>();
        let target_members = output
            .fields
            .values()
            .flat_map(|leaf| std::iter::once(leaf.target.as_str()).chain(leaf.decimal.as_deref()))
            .collect::<Vec<_>>();
        if source_members.len() != output.fields.len() + children.len()
            || source_members != attributes.keys().map(String::as_str).collect()
            || target_members
                .iter()
                .copied()
                .collect::<BTreeSet<_>>()
                .len()
                != target_members.len()
        {
            return Err(invalid(
                "Hardware projection must cover each source member exactly once",
            ));
        }
        output.required = attributes
            .iter()
            .filter(|(_, rule)| rule["requirement"] == "required")
            .map(|(name, _)| name.clone())
            .collect();
        if let Some(constraints) = object.get("constraints") {
            if constraints.as_object().is_none_or(|value| value.len() != 1) {
                return Err(invalid("Unsupported hardware object constraint"));
            }
            output.one_of = serde_json::from_value(constraints["at_least_one"].clone())?;
            if output.one_of.is_empty()
                || output
                    .one_of
                    .iter()
                    .any(|name| !attributes.contains_key(name))
            {
                return Err(invalid(
                    "Hardware presence constraint refers to an unknown member",
                ));
            }
        }
        Ok(output)
    }

    fn presence(&self, source: RawNode<'_>) -> Result<(), Refusal> {
        if self.required.iter().any(|name| source.get(name).is_none())
            || !self.one_of.is_empty() && !self.one_of.iter().any(|name| source.get(name).is_some())
        {
            return Err(Refusal::SourceValue);
        }
        Ok(())
    }
}

impl Leaf {
    fn project(&self, value: RawNode<'_>) -> Result<(&str, Value), Refusal> {
        match self.encoding {
            Encoding::Text | Encoding::Uuid => {
                let text = value.string().ok_or(Refusal::SourceValue)?;
                Ok((&self.target, Value::from(text)))
            }
            Encoding::Enumeration => {
                let code = value
                    .number()
                    .and_then(|number| number.as_i64())
                    .filter(|code| self.codes.contains(code))
                    .ok_or(Refusal::SourceValue)?;
                Ok((&self.target, Value::from(code)))
            }
            Encoding::Integer => {
                let value = value
                    .number()
                    .filter(|number| number.is_integer())
                    .ok_or(Refusal::SourceValue)?;
                if let Some(integer) = value.as_i64() {
                    return Ok((&self.target, Value::from(integer)));
                }
                let decimal = value.integer_text(32_766).ok_or(Refusal::OutputLimit)?;
                Ok((
                    self.decimal.as_deref().ok_or(Refusal::Representation)?,
                    Value::String(decimal),
                ))
            }
        }
    }
}

impl ReportedHardware {
    pub(crate) fn compile(declaration: Value, reference: &Value) -> Result<Self, Error> {
        let spec: Specification = serde_json::from_value(declaration)?;
        let objects = &reference["objects"];
        let attachment = &objects["network_proxy"]["attributes"][&spec.source];
        let hardware = &objects[&spec.object_type];
        if spec.source != "hw_info"
            || spec.object_type != "device_hw_info"
            || !schema_shape(attachment, "object_t", false)
            || attachment["object_type"] != spec.object_type
        {
            return Err(invalid(
                "Expected the scalar Proxy hardware source contract",
            ));
        }
        let sources = spec
            .children
            .iter()
            .map(|child| child.source.as_str())
            .collect::<BTreeSet<_>>();
        let targets = spec
            .children
            .iter()
            .map(|child| child.target.as_str())
            .collect::<BTreeSet<_>>();
        if sources.len() != spec.children.len()
            || targets.len() != spec.children.len()
            || spec.fields.iter().any(|leaf| {
                leaf.target == "proxy_ref"
                    || leaf.decimal.as_deref() == Some("proxy_ref")
                    || targets.contains(leaf.target.as_str())
                    || leaf
                        .decimal
                        .as_deref()
                        .is_some_and(|target| targets.contains(target))
            })
        {
            return Err(invalid("Hardware components overlap another target"));
        }
        let fields = Record::compile(spec.fields, hardware, &sources)?;
        let mut components = BTreeMap::new();
        for mut child in spec.children {
            let attr = &hardware["attributes"][&child.source];
            if !schema_shape(attr, "object_t", child.array)
                || attr["object_type"] != child.object_type
            {
                return Err(invalid(
                    "Hardware component shape differs from the pinned source",
                ));
            }
            let record = Record::compile(
                std::mem::take(&mut child.fields),
                &objects[&child.object_type],
                &BTreeSet::new(),
            )?;
            components.insert(child.source.clone(), (child, record));
        }
        Ok(Self { fields, components })
    }

    fn component(kind: &Component, plan: &Record, value: RawNode<'_>) -> Result<Value, Refusal> {
        let record = |input: RawNode<'_>| -> Result<Value, Refusal> {
            plan.presence(input)?;
            let mut fields = Map::new();
            for (name, value) in input.members().ok_or(Refusal::SourceValue)? {
                let rule = plan.fields.get(name).ok_or(Refusal::Representation)?;
                let (name, value) = rule.project(value)?;
                fields.insert(name.into(), value);
            }
            Ok(Value::Object(fields))
        };
        if !kind.array {
            return record(value);
        }
        let list = value.items().ok_or(Refusal::SourceValue)?;
        if list.len() > MAX_ROWS {
            return Err(Refusal::OutputLimit);
        }
        Ok(Value::Array(list.map(record).collect::<Result<_, _>>()?))
    }

    pub(crate) fn append(
        &self,
        mut candidate: Value,
        source: RawNode<'_>,
        relay_index: usize,
    ) -> Result<Value, Refusal> {
        let Some(hardware) = source.get("hw_info") else {
            return Ok(candidate);
        };
        let relay = format!("/related/{relay_index}");
        self.fields.presence(hardware)?;
        let mut fields = Map::from_iter([("proxy_ref".into(), Value::from(relay.as_str()))]);
        for (name, value) in hardware.members().ok_or(Refusal::SourceValue)? {
            if let Some(rule) = self.fields.fields.get(name) {
                let (field, value) = rule.project(value)?;
                fields.insert(field.into(), value);
            } else if let Some((kind, plan)) = self.components.get(name) {
                fields.insert(kind.target.clone(), Self::component(kind, plan, value)?);
            } else {
                return Err(Refusal::Representation);
            }
        }

        let owner = format!("{relay}/ecspect/proxy");
        let proxy = candidate
            .pointer(&owner)
            .and_then(Value::as_object)
            .ok_or(Refusal::Association)?;
        if proxy.get("context").and_then(Value::as_str) != Some("proxy_address") {
            return Err(Refusal::Association);
        }
        if let Some(previous) = proxy.get("hardware_ref") {
            let previous = previous.as_str().ok_or(Refusal::Association)?;
            let index = previous
                .strip_prefix(&format!("{POOL}/"))
                .and_then(|index| index.parse::<usize>().ok())
                .ok_or(Refusal::Association)?;
            if previous != format!("{POOL}/{index}")
                || candidate.pointer(previous).and_then(Value::as_object) != Some(&fields)
            {
                return Err(Refusal::TargetConflict);
            }
            return Ok(candidate);
        }
        let mut target = candidate.as_object_mut().ok_or(Refusal::ContextShape)?;
        for name in ["ecspect", "target"] {
            target = target
                .entry(name)
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .ok_or(Refusal::ContextShape)?;
        }
        let pool = target
            .entry("proxy_hardware")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or(Refusal::ContextShape)?;
        if pool.len() >= MAX_ROWS {
            return Err(Refusal::OutputLimit);
        }
        let reference = format!("{POOL}/{}", pool.len());
        pool.push(Value::Object(fields));
        candidate
            .pointer_mut(&owner)
            .and_then(Value::as_object_mut)
            .ok_or(Refusal::Association)?
            .insert("hardware_ref".into(), Value::String(reference));
        Ok(candidate)
    }
}
