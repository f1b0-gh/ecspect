//! Compile and publish the reported environment of one fresh Process occurrence.
use super::{linked::identity::add_pair, process_environment_binding::encode, *};
use crate::{raw_document::RawNode, validation::LinkedRecordValue};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EnvironmentProjection {
    pub(crate) source: String,
    pub(crate) source_object: String,
    pub(crate) values: String,
    pub(crate) separators: String,
    pub(crate) capture_field: String,
    pub(crate) capture: String,
    pub(crate) binding: String,
}

impl EnvironmentProjection {
    pub(super) fn check(
        &self,
        reference: &Value,
        source_owner: &str,
        target_owner: &str,
        native: &ValidationPlan,
        selectors: &[(&str, Option<&str>)],
    ) -> Result<(), Error> {
        let attr = &reference["objects"][source_owner]["attributes"][&self.source];
        let members = reference["objects"][&self.source_object]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("missing environment entry attributes"))?;
        if !name(&self.source)
            || attr["type"] != "object_t"
            || attr["is_array"] != true
            || attr["object_type"] != self.source_object
            || !matches!(
                attr["requirement"].as_str(),
                Some("optional" | "recommended" | "required")
            )
            || members.len() != 2
            || ["name", "value"].into_iter().any(|field| {
                let Some(member) = members.get(field) else {
                    return true;
                };
                member["type"] != "string_t"
                    || member["requirement"] != "required"
                    || !matches!(member.get("is_array"), None | Some(Value::Bool(false)))
                    || member.get("enum").is_some()
            })
        {
            return Err(invalid(
                "expected an ordered environment array with required text pairs",
            ));
        }
        let marker = serde_json::to_vec(&self.capture)?;
        let marker = RawDocument::parse(&marker)?;
        if !native.admits_environment_projection(
            &self.binding,
            target_owner,
            &self.values,
            &self.separators,
        ) || !native.linked_record_value(
            target_owner,
            &self.capture_field,
            selectors,
            LinkedRecordValue::Constant(marker.root()),
        ) {
            return Err(invalid(
                "missing the exact native environment binding or capture marker",
            ));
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
        let Some(source) = record.get(&self.source) else {
            return Ok(());
        };
        let result = encode(source, *budget)?;
        charge(budget, result.charged_bytes)?;
        charge(
            budget,
            self.capture_field.len()
                + self.capture.len()
                + self.values.len()
                + self.separators.len()
                + 192,
        )?;
        let (values, pairs) = output;
        add_pair(&self.source, &self.values, pointers, pairs, budget)?;
        for index in 0..result.bindings.len() {
            let target = format!("{}/{index}", self.values);
            for member in ["name", "value"] {
                let source = format!("{}/{index}/{member}", self.source);
                add_pair(&source, &target, pointers, pairs, budget)?;
            }
        }
        values.insert(
            self.values.clone(),
            Value::Array(result.bindings.into_iter().map(Value::String).collect()),
        );
        values.insert(
            self.separators.clone(),
            Value::Array(
                result
                    .separator_ordinals
                    .into_iter()
                    .map(Value::from)
                    .collect(),
            ),
        );
        values.insert(
            self.capture_field.clone(),
            Value::String(self.capture.clone()),
        );
        Ok(())
    }
}
