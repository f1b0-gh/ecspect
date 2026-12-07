//! Construct independent typed ancestor records under one Process occurrence.
use super::{linked::identity::add_pair, *};
use crate::{raw_document::RawNode, validation::LinkedRecordValue};

pub(crate) const SOURCE: &str = "ancestry";
const MAX_ANCESTORS: usize = 4096;
const MAX_DECIMAL_BYTES: usize = 32_766;
const PRESENCE: [&str; 6] = ["cmd_line", "name", "path", "pid", "uid", "cpid"];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Member {
    pub(crate) source: String,
    pub(crate) target: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Ancestry {
    pub(crate) target: String,
    pub(crate) fields: Vec<Member>,
}

impl Member {
    fn source_type(&self) -> Option<&'static str> {
        Some(match self.source.as_str() {
            "cmd_line" | "path" | "uid" => "string_t",
            "cpid" => "uuid_t",
            "created_time" => "timestamp_t",
            "created_time_dt" => "datetime_t",
            "name" => "process_name_t",
            "pid" => "integer_t",
            "uid_numeric" => "long_t",
            _ => return None,
        })
    }

    fn target_domain(&self) -> LinkedRecordValue<'static> {
        match self.source.as_str() {
            "created_time" | "uid_numeric" => LinkedRecordValue::Integer,
            "pid" => LinkedRecordValue::IntegerDecimal {
                max_bytes: MAX_DECIMAL_BYTES,
            },
            _ => LinkedRecordValue::Text,
        }
    }

    fn write_value(&self, value: RawNode<'_>, budget: &mut usize) -> Result<Value, Refusal> {
        match self.target_domain() {
            LinkedRecordValue::Integer => value
                .number()
                .and_then(|number| number.as_i64())
                .map(Value::from)
                .ok_or(Refusal::SourceValue),
            LinkedRecordValue::IntegerDecimal { max_bytes } => {
                let number = value
                    .number()
                    .filter(|number| number.is_integer())
                    .ok_or(Refusal::SourceValue)?;
                let exact = number
                    .integer_text(max_bytes.min(*budget))
                    .ok_or(Refusal::OutputLimit)?;
                charge(budget, exact.len())?;
                Ok(Value::String(exact))
            }
            _ => {
                let text = value.string().ok_or(Refusal::SourceValue)?;
                charge(budget, text.len())?;
                Ok(Value::String(text.to_owned()))
            }
        }
    }
}

impl Ancestry {
    pub(super) fn check(
        &self,
        reference: &Value,
        source_owner: &str,
        owner: &str,
        native: &ValidationPlan,
    ) -> Result<(), Error> {
        let parent = &reference["objects"][source_owner]["attributes"][SOURCE];
        let entity = &reference["objects"]["process_entity"];
        let attributes = entity["attributes"]
            .as_object()
            .ok_or_else(|| invalid("Process Entity fields missing"))?;
        let required = entity["constraints"]["at_least_one"]
            .as_array()
            .ok_or_else(|| invalid("Process Entity presence alternatives missing"))?;
        let target = format!("{owner}.{}", self.target);
        if parent["type"] != "object_t"
            || parent["is_array"] != true
            || parent["object_type"] != "process_entity"
            || required.len() != PRESENCE.len()
            || !PRESENCE
                .iter()
                .all(|member| required.iter().any(|value| value == *member))
            || self.fields.len() != 9
            || attributes.len() != 9
            || self.target != "ecspect.ancestors"
            || !native.object_selector(&target)?.is_array_leaf()
        {
            return Err(invalid(
                "Process ancestry source coverage or native occurrences differ",
            ));
        }
        let mut sources = BTreeSet::new();
        let mut targets = BTreeSet::new();
        for field in &self.fields {
            let source = attributes
                .get(&field.source)
                .ok_or_else(|| invalid("Unknown Process Entity source member"))?;
            if field.source_type() != source["type"].as_str()
                || field.source_type().is_none()
                || !matches!(source.get("is_array"), None | Some(Value::Bool(false)))
                || !matches!(
                    source["requirement"].as_str(),
                    Some("optional" | "recommended")
                )
                || !name(&field.target)
                || !sources.insert(&field.source)
                || !targets.insert(&field.target)
                || !native.linked_record_value(&target, &field.target, &[], field.target_domain())
            {
                return Err(invalid(
                    "Process ancestry member type, uniqueness or native destination differs",
                ));
            }
        }
        Ok(())
    }

    pub(super) fn write(
        &self,
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let Some(source) = record.get(SOURCE) else {
            return Ok(());
        };
        let items = source.items().ok_or(Refusal::SourceValue)?;
        if items.len() > MAX_ANCESTORS {
            return Err(Refusal::OutputLimit);
        }
        let target = self.target.replace('.', "/");
        let mut values = Vec::new();
        let mut witnesses = Vec::new();
        add_pair(SOURCE, &target, pointers, &mut witnesses, budget)?;
        for (index, item) in items.enumerate() {
            let members = item.members().ok_or(Refusal::SourceValue)?;
            if !PRESENCE.iter().any(|member| item.get(member).is_some()) {
                return Err(Refusal::SourceValue);
            }
            let source = format!("{SOURCE}/{index}");
            let target = format!("{target}/{index}");
            add_pair(&source, &target, pointers, &mut witnesses, budget)?;
            let mut projected = Map::new();
            for (name, value) in members {
                let member = self
                    .fields
                    .iter()
                    .find(|field| field.source == name)
                    .ok_or(Refusal::SourceValue)?;
                let value = member.write_value(value, budget)?;
                add_pair(
                    &format!("{source}/{}", member.source),
                    &format!("{target}/{}", member.target),
                    pointers,
                    &mut witnesses,
                    budget,
                )?;
                projected.insert(member.target.clone(), value);
            }
            values.push(Value::Object(projected));
        }
        let (fields, pairs) = output;
        fields.insert(self.target.clone(), Value::Array(values));
        pairs.extend(witnesses);
        Ok(())
    }
}
