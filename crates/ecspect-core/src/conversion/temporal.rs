//! Admission of pinned temporal source shapes and official ECS destinations.
use super::{
    DurationRule, Error, Refusal, TemporalCondition, TimestampRule, TimezoneRule, invalid,
    temporal_values,
};
use crate::{ecs::EcsReference, raw_document::RawNode};
use serde_json::{Map, Value};

pub(super) struct Prepared {
    required_source: bool,
    condition: Option<TemporalCondition>,
}

fn condition(
    condition: Option<TemporalCondition>,
    attributes: &Map<String, Value>,
) -> Result<Option<TemporalCondition>, Error> {
    if let Some(TemporalCondition::Aggregate) = condition {
        let count = attributes
            .get("count")
            .ok_or_else(|| invalid("aggregate condition requires source count"))?;
        if count["type"] != "integer_t" || count["is_array"] == true || count.get("enum").is_some()
        {
            return Err(invalid(
                "aggregate condition requires scalar integer_t count without enum",
            ));
        }
        if !source_pair(attributes, "time", "time_dt")? {
            return Err(invalid(
                "aggregate condition requires the primary source epoch",
            ));
        }
        source_pair(attributes, "start_time", "start_time_dt")?;
    }
    Ok(condition)
}

fn target(
    reference: &EcsReference,
    path: &str,
    kind: &str,
    owner: Option<&str>,
) -> Result<(), Error> {
    if let Some(field) = reference.fields.get(path) {
        if field.kind != kind || field.many || owner.is_some() {
            return Err(invalid(
                "temporal ECS target requires its official scalar type without a native owner",
            ));
        }
    } else if owner.is_none() {
        return Err(invalid("native temporal target requires an explicit owner"));
    }
    // Current native ownership and the selected FieldSchema are checked separately.
    Ok(())
}

pub(super) fn source_pair(
    attributes: &Map<String, Value>,
    epoch_field: &str,
    text_field: &str,
) -> Result<bool, Error> {
    let epoch = attributes
        .get(epoch_field)
        .ok_or_else(|| invalid("unknown epoch source"))?;
    let text = attributes
        .get(text_field)
        .ok_or_else(|| invalid("unknown datetime source"))?;
    if epoch["type"] != "timestamp_t"
        || text["type"] != "datetime_t"
        || epoch["is_array"] == true
        || text["is_array"] == true
        || epoch.get("enum").is_some()
        || text.get("enum").is_some()
        || text_field != format!("{}_dt", epoch_field)
        || !text["profiles"]
            .as_array()
            .is_some_and(|p| p.iter().any(|v| v == "datetime"))
        || epoch["description"].as_str().is_none()
        || epoch["description"] != text["description"]
        || epoch["caption"] != text["caption"]
    {
        return Err(invalid(
            "paired timestamp requires the scalar epoch and its pinned datetime profile alias",
        ));
    }
    Ok(epoch["requirement"] == "required")
}

impl Prepared {
    pub(super) fn compile(
        rule: &TimestampRule,
        attributes: &Map<String, Value>,
        reference: &EcsReference,
    ) -> Result<Self, Error> {
        let required_source =
            source_pair(attributes, &rule.source_field, &rule.source_datetime_field)?;
        target(
            reference,
            &rule.target_path,
            "date",
            rule.target_object.as_deref(),
        )?;
        Ok(Self {
            required_source,
            condition: condition(rule.source_condition, attributes)?,
        })
    }

    pub(super) fn check_presence(&self, present: bool) -> Result<(), Refusal> {
        if self.required_source && !present {
            return Err(Refusal::SourceValue);
        }
        Ok(())
    }

    pub(super) fn check_condition(&self, root: RawNode<'_>, present: bool) -> Result<(), Refusal> {
        if present && let Some(TemporalCondition::Aggregate) = self.condition {
            let count = root
                .get("count")
                .ok_or(Refusal::SourceAggregationCountMissing)?;
            let value = count
                .number()
                .filter(|v| v.is_integer() && !v.is_negative())
                .ok_or(Refusal::SourceAggregationCountInvalid)?;
            // A nonnegative integer outside i64's domain is necessarily >= 2.
            // The predicate does not project count, so impose no target bound.
            if value.as_i64().is_some_and(|v| v < 2) {
                return Err(Refusal::SourceNotAggregate);
            }
            let epoch = root
                .get("time")
                .ok_or(Refusal::SourceAggregationTimeMissing)?;
            let primary = temporal_values::timestamp_fields(Some(epoch), root.get("time_dt"))
                .map_err(refusal)?
                .ok_or(Refusal::SourceAggregationTimeMissing)?;
            let start = temporal_values::timestamp_fields(
                root.get("start_time"),
                root.get("start_time_dt"),
            )
            .map_err(refusal)?;
            if start.as_deref().is_some_and(|start| start != primary) {
                return Err(Refusal::SourceAggregationTimeConflict);
            }
        }
        Ok(())
    }
}

pub(super) fn check_duration(
    rule: &DurationRule,
    attributes: &Map<String, Value>,
    reference: &EcsReference,
) -> Result<Prepared, Error> {
    let attr = attributes
        .get(&rule.source_field)
        .ok_or_else(|| invalid("unknown duration source"))?;
    if rule.source_field != "duration"
        || attr["type"] != "long_t"
        || attr["is_array"] == true
        || attr.get("enum").is_some()
    {
        return Err(invalid(
            "duration scaling requires the pinned scalar long duration attribute",
        ));
    }
    target(
        reference,
        &rule.target_path,
        "long",
        rule.target_object.as_deref(),
    )?;
    Ok(Prepared {
        required_source: attr["requirement"] == "required",
        condition: condition(rule.source_condition, attributes)?,
    })
}

pub(super) fn refusal(error: temporal_values::Error) -> Refusal {
    use temporal_values::Error as ValueError;
    match error {
        ValueError::Conflict => Refusal::SourceTimeConflict,
        ValueError::Precision => Refusal::SourceTimePrecision,
        ValueError::MissingOffset | ValueError::UnknownOffset => Refusal::SourceTimeOffset,
        ValueError::Range => Refusal::SourceTimeRange,
        ValueError::LeapSecond => Refusal::SourceTimeLeapSecond,
        ValueError::DurationOverflow => Refusal::DurationOverflow,
        ValueError::WindowOrder => Refusal::SourceWindowOrder,
        ValueError::WindowDuration => Refusal::SourceWindowDuration,
        ValueError::Syntax
        | ValueError::Parse(_)
        | ValueError::SourceType
        | ValueError::NegativeDuration => Refusal::SourceValue,
    }
}

#[cfg(test)]
#[path = "aggregate_primary_admission_tests.rs"]
mod primary_admission_tests;

/// Narrow admission: the pinned minute offset is not an arbitrary integer mapping.
pub(super) fn check_timezone(
    rule: &TimezoneRule,
    attributes: &Map<String, Value>,
    reference: &EcsReference,
) -> Result<Prepared, Error> {
    let attr = attributes
        .get(&rule.source_field)
        .ok_or_else(|| invalid("unknown timezone source"))?;
    if rule.source_field != "timezone_offset"
        || attr["type"] != "integer_t"
        || attr["is_array"] == true
        || attr.get("enum").is_some()
        || rule.target_path != "event.timezone"
    {
        return Err(invalid(
            "timezone requires the pinned scalar integer offset and event.timezone",
        ));
    }
    target(reference, &rule.target_path, "keyword", None)?;
    Ok(Prepared {
        required_source: attr["requirement"] == "required",
        condition: None,
    })
}
