//! Construct a typed list inside its fresh owner without moving the records.
use super::*;
use crate::conversion::ObjectTextSourceEncoding::{Text, TextArray};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rule {
    pub(super) source: String,
    pub(super) target: String,
    pub(super) fields: Vec<RecordField>,
}

pub(super) struct Prepared {
    fields: fields::Prepared,
    presence: source_presence::Plan,
}

impl Rule {
    pub(super) fn compile(
        &self,
        declaration: &Declaration,
        reference: &Value,
        class: &str,
        native: &ValidationPlan,
    ) -> Result<Prepared, Error> {
        let attr = fields::attribute(reference, &declaration.source_object, &self.source)?;
        let object = attr["object_type"]
            .as_str()
            .filter(|_| attr["type"] == "object_t" && attr["is_array"] == true)
            .ok_or_else(|| invalid("inline text records require a pinned source object array"))?;
        let sources: BTreeSet<_> = self
            .fields
            .iter()
            .map(|field| field.source.as_str())
            .collect();
        let targets: BTreeSet<_> = self
            .fields
            .iter()
            .map(|field| field.target.as_str())
            .collect();
        if !name(&self.source)
            || !path(&self.target)
            || sources.is_empty()
            || sources.len() > 16
            || sources.len() != self.fields.len()
            || targets.len() != self.fields.len()
        {
            return Err(invalid("invalid inline text record owner or field layout"));
        }
        let mut target_members = Vec::new();
        for field in &self.fields {
            let kind = match field.source_encoding {
                Text => LinkedRecordValue::Text,
                TextArray => LinkedRecordValue::TextArray,
                _ => return Err(invalid("inline records admit only typed text fields")),
            };
            if !name(&field.source) || !name(&field.target) {
                return Err(invalid("inline text member requires a direct native field"));
            }
            target_members.push((field.target.as_str(), kind));
        }
        declaration.check_value(
            native,
            None,
            &self.target,
            LinkedRecordValue::ObjectArray(&target_members),
        )?;
        let source = format!("{}.{}", declaration.source_path.join("."), self.source);
        let presence = source_presence::Plan::compile_with_record_domains(reference, object)?;
        let fields = fields::Prepared::compile_members(
            &self.fields,
            object,
            &source,
            &sources.into_iter().collect::<Vec<_>>(),
            reference,
            class,
        )?;
        Ok(Prepared { fields, presence })
    }

    pub(super) fn build(
        &self,
        plan: &Prepared,
        source: RawNode<'_>,
        (from, to): (&str, &str),
        output: (
            &mut Map<String, Value>,
            &mut Vec<RecordPair>,
            &mut Vec<String>,
        ),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let Some(list) = source.get(&self.source) else {
            return Ok(());
        };
        let (values, pairs, unconverted) = output;
        let source_path = format!("{from}/{}", self.source);
        let target_path = format!("{to}/{}", self.target.replace('.', "/"));
        let members: Vec<_> = self
            .fields
            .iter()
            .map(|field| field.source.as_str())
            .collect();
        let mut records = Vec::new();
        for (index, record) in list.items().ok_or(Refusal::SourceValue)?.enumerate() {
            if index >= 4096 {
                return Err(Refusal::OutputLimit);
            }
            plan.presence
                .validate(record)
                .map_err(|_| Refusal::SourceValue)?;
            let from = format!("{source_path}/{index}");
            let to = format!("{target_path}/{index}");
            charge(budget, from.len() + to.len() + 64)?;
            let mut projected = Map::new();
            plan.fields.build_fields(
                &self.fields,
                record,
                (&from, &to),
                (&mut projected, pairs),
                budget,
            )?;
            fields::unconverted_members(&members, record, "", &from, unconverted, budget)?;
            records.push(Value::Object(projected));
        }
        charge(budget, source_path.len() + target_path.len() + 64)?;
        pairs.push(RecordPair {
            source: source_path,
            target: target_path,
        });
        values.insert(self.target.clone(), Value::Array(records));
        Ok(())
    }
}
