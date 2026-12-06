//! Project an agent list reported by one Proxy relay, including nested policies.
use super::{Refusal, source_presence::Plan};
use crate::{Error, raw_document::RawNode};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

const POOL: &str = "/ecspect/target/proxy_agents";
const MAX_RECORDS: usize = 4096;
const MAX_POLICY_DATA_BYTES: usize = 65_536;
const COMPANIONS: &[(&str, &str, &str)] = &[
    ("policy", "uid_numeric", "uid"),
    ("group", "uid_numeric", "uid"),
];

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Encoding {
    Text,
    TextArray,
    Long,
    Enumeration,
    Boolean,
    Json,
    Object,
    ObjectArray,
}

impl Encoding {
    fn source_shape(self) -> (&'static str, bool) {
        match self {
            Self::Text => ("string_t", false),
            Self::TextArray => ("string_t", true),
            Self::Long => ("long_t", false),
            Self::Enumeration => ("integer_t", false),
            Self::Boolean => ("boolean_t", false),
            Self::Json => ("json_t", false),
            Self::Object => ("object_t", false),
            Self::ObjectArray => ("object_t", true),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    source: String,
    target: String,
    encoding: Encoding,
    #[serde(default)]
    codes: BTreeSet<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    object_type: String,
    fields: Vec<Field>,
    require_one: Vec<String>,
}

struct Member {
    field: Field,
    child: Option<String>,
}

pub(crate) struct ReportedAgents {
    presence: Plan,
    records: BTreeMap<String, BTreeMap<String, Member>>,
}

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}

impl ReportedAgents {
    pub(crate) fn compile(projection: Value, reference: &Value) -> Result<Self, Error> {
        let objects = &reference["objects"];
        let attachment = &objects["network_proxy"]["attributes"]["agent_list"];
        if attachment["type"] != "object_t"
            || attachment["object_type"] != "agent"
            || attachment["is_array"] != true
        {
            return Err(invalid("Expected the pinned Proxy agent list"));
        }
        let mut records = BTreeMap::new();
        for row in serde_json::from_value::<Vec<Record>>(projection)? {
            let authority = &objects[&row.object_type];
            let attributes = authority["attributes"]
                .as_object()
                .ok_or_else(|| invalid("Missing agent projection object"))?;
            let anchors: Vec<String> =
                serde_json::from_value(authority["constraints"]["at_least_one"].clone())?;
            if row.require_one != anchors {
                return Err(invalid("Agent presence differs from the pinned source"));
            }
            let mut fields = BTreeMap::new();
            let mut targets = BTreeSet::new();
            for field in row.fields {
                let attr = attributes
                    .get(&field.source)
                    .ok_or_else(|| invalid("Unknown agent source member"))?;
                let (kind, array) = field.encoding.source_shape();
                let codes = match attr.get("enum") {
                    Some(codes) => codes
                        .as_object()
                        .ok_or_else(|| invalid("Invalid agent vocabulary"))?
                        .keys()
                        .map(|code| code.parse::<i64>())
                        .collect::<Result<BTreeSet<_>, _>>()
                        .map_err(|_| invalid("Invalid agent code"))?,
                    None => BTreeSet::new(),
                };
                if attr["type"] != kind
                    || attr.get("is_array").unwrap_or(&Value::Bool(false)) != &Value::Bool(array)
                    || matches!(field.encoding, Encoding::Enumeration) == codes.is_empty()
                    || field.codes != codes
                    || !targets.insert(field.target.clone())
                {
                    return Err(invalid(
                        "Agent field mapping differs from the pinned source",
                    ));
                }
                let child = attr["object_type"].as_str().map(str::to_owned);
                if fields
                    .insert(field.source.clone(), Member { field, child })
                    .is_some()
                {
                    return Err(invalid("Duplicate agent source member"));
                }
            }
            if fields.len() != attributes.len() || records.insert(row.object_type, fields).is_some()
            {
                return Err(invalid(
                    "Agent projection must cover each source member once",
                ));
            }
        }
        if records
            .keys()
            .map(String::as_str)
            .ne(["agent", "group", "policy"])
        {
            return Err(invalid("Unexpected agent projection owners"));
        }
        Ok(Self {
            presence: Plan::compile_projection(reference, "agent", COMPANIONS)?,
            records,
        })
    }

    fn project_record(
        &self,
        owner: &str,
        raw: RawNode<'_>,
        remaining: &mut usize,
    ) -> Result<Value, Refusal> {
        *remaining = remaining.checked_sub(1).ok_or(Refusal::OutputLimit)?;
        let fields = self.records.get(owner).ok_or(Refusal::Representation)?;
        let mut result = Map::new();
        for (name, value) in raw.members().ok_or(Refusal::SourceValue)? {
            let Member { field, child } = fields.get(name).ok_or(Refusal::Representation)?;
            let output = match field.encoding {
                Encoding::Text => Value::from(value.string().ok_or(Refusal::SourceValue)?),
                Encoding::TextArray => Value::Array(
                    value
                        .items()
                        .ok_or(Refusal::SourceValue)?
                        .map(|item| item.string().map(Value::from).ok_or(Refusal::SourceValue))
                        .collect::<Result<_, _>>()?,
                ),
                Encoding::Long | Encoding::Enumeration => Value::from(
                    value
                        .number()
                        .and_then(|number| number.as_i64())
                        .ok_or(Refusal::SourceValue)?,
                ),
                Encoding::Boolean => Value::from(value.boolean().ok_or(Refusal::SourceValue)?),
                Encoding::Json => {
                    let json = value.write_compact().map_err(|_| Refusal::SourceValue)?;
                    if json.len() > MAX_POLICY_DATA_BYTES {
                        return Err(Refusal::OutputLimit);
                    }
                    Value::String(json)
                }
                Encoding::Object => self.project_record(
                    child.as_deref().ok_or(Refusal::Representation)?,
                    value,
                    remaining,
                )?,
                Encoding::ObjectArray => Value::Array(
                    value
                        .items()
                        .ok_or(Refusal::SourceValue)?
                        .map(|item| {
                            self.project_record(
                                child.as_deref().ok_or(Refusal::Representation)?,
                                item,
                                remaining,
                            )
                        })
                        .collect::<Result<_, _>>()?,
                ),
            };
            result.insert(field.target.clone(), output);
        }
        Ok(Value::Object(result))
    }

    pub(crate) fn append(
        &self,
        mut candidate: Value,
        source: RawNode<'_>,
        relay_index: usize,
    ) -> Result<Value, Refusal> {
        let relay = format!("/related/{relay_index}");
        let relay_owner = format!("{relay}/ecspect/proxy");
        let proxy = candidate.pointer(&relay_owner).and_then(Value::as_object);
        let previous = proxy.and_then(|proxy| proxy.get("agents_ref"));
        let Some(list) = source.get("agent_list") else {
            return if previous.is_some() {
                Err(Refusal::TargetWithoutSource)
            } else {
                Ok(candidate)
            };
        };
        if proxy
            .and_then(|proxy| proxy.get("context"))
            .and_then(Value::as_str)
            != Some("proxy_address")
        {
            return Err(Refusal::Association);
        }
        let mut remaining = MAX_RECORDS;
        let mut agents = Vec::new();
        for item in list.items().ok_or(Refusal::SourceValue)? {
            self.presence
                .validate(item)
                .map_err(|_| Refusal::SourceValue)?;
            agents.push(self.project_record("agent", item, &mut remaining)?);
        }
        let observation = json!({"proxy_ref": relay, "agents": agents});
        if let Some(previous) = previous {
            let previous = previous.as_str().ok_or(Refusal::Association)?;
            let index = previous
                .strip_prefix(POOL)
                .and_then(|suffix| suffix.strip_prefix('/'))
                .and_then(|index| index.parse::<usize>().ok())
                .ok_or(Refusal::Association)?;
            if previous != format!("{POOL}/{index}")
                || candidate.pointer(previous) != Some(&observation)
            {
                return Err(Refusal::TargetConflict);
            }
            return Ok(candidate);
        }
        let mut parent = candidate.as_object_mut().ok_or(Refusal::ContextShape)?;
        for name in ["ecspect", "target"] {
            parent = parent
                .entry(name)
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .ok_or(Refusal::ContextShape)?;
        }
        let pool = parent
            .entry("proxy_agents")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or(Refusal::ContextShape)?;
        if pool.len() >= MAX_RECORDS {
            return Err(Refusal::OutputLimit);
        }
        let pointer = format!("{POOL}/{}", pool.len());
        pool.push(observation);
        candidate
            .pointer_mut(&relay_owner)
            .and_then(Value::as_object_mut)
            .ok_or(Refusal::Association)?
            .insert("agents_ref".into(), Value::String(pointer));
        Ok(candidate)
    }
}
