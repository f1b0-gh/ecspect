//! Paired source timestamps copied only where supplied, without inferred fields.
use super::*;
use crate::{
    conversion::{temporal, temporal_values},
    raw_document::RawNode,
};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecordTimestamp {
    pub source_field: String,
    pub source_datetime_field: String,
    pub target_millis: String,
    pub target_datetime: String,
}
impl RecordTimestamp {
    pub(crate) fn sources(&self) -> [&str; 2] {
        [&self.source_field, &self.source_datetime_field]
    }
    pub(crate) fn targets(&self) -> [&str; 2] {
        [&self.target_millis, &self.target_datetime]
    }
}

pub(in crate::conversion) struct Prepared {
    required: [bool; 2],
}
impl Prepared {
    pub(in crate::conversion) fn compile(
        pair: &RecordTimestamp,
        reference: &Value,
        object: &str,
    ) -> Result<Self, Error> {
        Self::compile_sources(pair.sources(), reference, object)
    }

    pub(in crate::conversion) fn compile_sources(
        sources: [&str; 2],
        reference: &Value,
        object: &str,
    ) -> Result<Self, Error> {
        let attrs = reference["objects"][object]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("owned timestamp source attributes missing"))?;
        temporal::source_pair(attrs, sources[0], sources[1])?;
        let mut required = [false; 2];
        for (index, field) in sources.into_iter().enumerate() {
            required[index] = match attrs[field]["requirement"].as_str() {
                Some("required") => true,
                Some("recommended" | "optional") => false,
                _ => return Err(invalid("owned timestamp requires explicit source presence")),
            };
        }
        Ok(Self { required })
    }
    pub(in crate::conversion) fn values(
        &self,
        pair: &RecordTimestamp,
        node: RawNode<'_>,
    ) -> Result<[Option<Value>; 2], Refusal> {
        self.supplied(pair.sources(), node)
    }

    pub(in crate::conversion) fn supplied(
        &self,
        sources: [&str; 2],
        node: RawNode<'_>,
    ) -> Result<[Option<Value>; 2], Refusal> {
        let epoch = node.get(sources[0]);
        let text = node.get(sources[1]);
        if (self.required[0] && epoch.is_none()) || (self.required[1] && text.is_none()) {
            return Err(Refusal::SourceValue);
        }
        // Reuse exact paired-instant admission, including offset, calendar, precision,
        // range and disagreement refusals. Its canonical text is deliberately not copied.
        temporal_values::timestamp_fields(epoch, text).map_err(temporal::refusal)?;
        let epoch = epoch
            .map(|value| {
                value
                    .number()
                    .and_then(|n| n.as_i64())
                    .map(Value::from)
                    .ok_or(Refusal::SourceValue)
            })
            .transpose()?;
        let text = text
            .map(|value| {
                value
                    .string()
                    .map(|s| Value::String(s.to_owned()))
                    .ok_or(Refusal::SourceValue)
            })
            .transpose()?;
        Ok([epoch, text])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn pair() -> RecordTimestamp {
        RecordTimestamp {
            source_field: "created_time".into(),
            source_datetime_field: "created_time_dt".into(),
            target_millis: "created_time_millis".into(),
            target_datetime: "created_time_dt".into(),
        }
    }
    fn reference() -> Value {
        json!({"objects":{"note":{"attributes":{
            "created_time":{"type":"timestamp_t","requirement":"recommended","is_array":false,"description":"Creation time","caption":"Created"},
            "created_time_dt":{"type":"datetime_t","requirement":"optional","is_array":false,"description":"Creation time","caption":"Created","profiles":["datetime"]}
        }}}})
    }
    #[test]
    fn supplied_temporal_values_are_exact_and_never_synthesized() -> Result<(), Error> {
        let pair = pair();
        let prepared = Prepared::compile(&pair, &reference(), "note")?;
        for (raw, expected) in [
            (r#"{}"#, [None, None]),
            (r#"{"created_time":-1}"#, [Some(json!(-1)), None]),
            (
                r#"{"created_time_dt":"1970-01-01T01:00:01.001+01:00"}"#,
                [None, Some(json!("1970-01-01T01:00:01.001+01:00"))],
            ),
            (
                r#"{"created_time":1.001e3,"created_time_dt":"1970-01-01T00:00:01.001000Z"}"#,
                [
                    Some(json!(1001)),
                    Some(json!("1970-01-01T00:00:01.001000Z")),
                ],
            ),
            (
                r#"{"created_time":-62135596800000}"#,
                [Some(json!(-62135596800000i64)), None],
            ),
            (
                r#"{"created_time":253402300799999}"#,
                [Some(json!(253402300799999i64)), None],
            ),
        ] {
            let doc = RawDocument::parse(raw.as_bytes())?;
            assert_eq!(
                prepared
                    .values(&pair, doc.root())
                    .map_err(|r| invalid(format!("{r:?}")))?,
                expected
            );
        }
        for raw in [
            r#"{"created_time":null}"#,
            r#"{"created_time":1.1}"#,
            r#"{"created_time":"1"}"#,
            r#"{"created_time":true}"#,
            r#"{"created_time":9223372036854775808}"#,
            r#"{"created_time":253402300800000}"#,
            r#"{"created_time":-62135596800001}"#,
            r#"{"created_time_dt":null}"#,
            r#"{"created_time_dt":""}"#,
            r#"{"created_time_dt":"2026-02-30T00:00:00Z"}"#,
            r#"{"created_time_dt":"1970-01-01T00:00:00.0001Z"}"#,
            r#"{"created_time_dt":"1970-01-01T00:00:00-00:00"}"#,
            r#"{"created_time_dt":"1970-01-01T00:00:60Z"}"#,
            r#"{"created_time_dt":"1970-01-01T00:00:00"}"#,
            r#"{"created_time":0,"created_time_dt":"1970-01-01T00:00:00.001Z"}"#,
        ] {
            assert!(
                prepared
                    .values(&pair, RawDocument::parse(raw.as_bytes())?.root())
                    .is_err(),
                "accepted {raw}"
            );
        }
        Ok(())
    }
    #[test]
    fn temporal_declarations_require_pinned_aliases_and_presence() -> Result<(), Error> {
        let pair = pair();
        for (pointer, value) in [
            (
                "/objects/note/attributes/created_time/type",
                json!("integer_t"),
            ),
            (
                "/objects/note/attributes/created_time_dt/type",
                json!("string_t"),
            ),
            (
                "/objects/note/attributes/created_time_dt/profiles",
                json!([]),
            ),
            (
                "/objects/note/attributes/created_time_dt/description",
                json!("Other time"),
            ),
            (
                "/objects/note/attributes/created_time/requirement",
                Value::Null,
            ),
            (
                "/objects/note/attributes/created_time_dt/is_array",
                json!(true),
            ),
        ] {
            let mut reference = reference();
            *reference
                .pointer_mut(pointer)
                .ok_or_else(|| invalid("fixture pointer"))? = value;
            assert!(Prepared::compile(&pair, &reference, "note").is_err());
        }
        for field in pair.sources() {
            let mut reference = reference();
            reference["objects"]["note"]["attributes"][field]["requirement"] = json!("required");
            let prepared = Prepared::compile(&pair, &reference, "note")?;
            assert!(
                prepared
                    .values(&pair, RawDocument::parse(b"{}")?.root())
                    .is_err()
            );
        }
        Ok(())
    }
    #[test]
    fn owned_time_writers_refuse_collisions_and_oversized_declarations() -> Result<(), Error> {
        let value = json!({"id":"notes","meaning":"Retain declared temporal values.",
            "source_object":"note","target_owner":"event.ecspect.note_observation","target_discriminator":"identity_binding",
            "fields":[{"source":"comment","target":"comment"}],"timestamps":[pair()],
            "partitions":[{"source_path":"notes","tag":"contextual_note"}]});
        serde_json::from_value::<RecordGroup>(value.clone())?.check()?;
        for (field, replacement) in [
            ("source_field", "comment"),
            ("source_datetime_field", "created_time"),
            ("target_millis", "comment"),
            ("target_datetime", "identity_binding"),
            ("target_datetime", "created_time_millis"),
            ("source_field", "bad..path"),
            ("target_millis", ""),
        ] {
            let mut bad = value.clone();
            bad["timestamps"][0][field] = json!(replacement);
            assert!(serde_json::from_value::<RecordGroup>(bad)?.check().is_err());
        }
        let unique_pairs = |count| {
            (0..count)
                .map(|index| RecordTimestamp {
                    source_field: format!("time_{index}"),
                    source_datetime_field: format!("time_{index}_dt"),
                    target_millis: format!("time_{index}_millis"),
                    target_datetime: format!("time_{index}_dt"),
                })
                .collect::<Vec<_>>()
        };
        let mut bounded = value;
        bounded["timestamps"] = json!(unique_pairs(8));
        serde_json::from_value::<RecordGroup>(bounded.clone())?.check()?;
        let mut bad = bounded.clone();
        bad["timestamps"] = json!(unique_pairs(9));
        assert!(serde_json::from_value::<RecordGroup>(bad)?.check().is_err());
        let unique_fields = |count| {
            (0..count)
                .map(|index| json!({"source":format!("text_{index}"),"target":format!("text_{index}")}))
                .collect::<Vec<_>>()
        };
        bounded["fields"] = json!(unique_fields(16));
        serde_json::from_value::<RecordGroup>(bounded.clone())?.check()?;
        bounded["fields"] = json!(unique_fields(17));
        assert!(
            serde_json::from_value::<RecordGroup>(bounded)?
                .check()
                .is_err()
        );
        Ok(())
    }
}
