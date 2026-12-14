//! Inline constants and finite enum branches share the runtime declarations.
use super::*;
use crate::conversion::EnumerationRule;
fn optional_array<'a>(node: &'a Value, key: &str) -> Result<&'a [Value], Error> {
    match node.get(key) {
        None => Ok(&[]),
        Some(value) => value
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| invalid("source-owned optional member array malformed")),
    }
}
pub(super) fn append(
    node: &Value,
    source_path: &str,
    target: &str,
    ancestry: &[Value],
    output: &mut Vec<RecordProjectionBranch>,
) -> Result<(), Error> {
    let integers: Vec<crate::conversion::AnchoredRecordInteger> = optional_array(node, "integers")?
        .iter()
        .map(|value| serde_json::from_value(value.clone()))
        .collect::<Result<_, _>>()?;
    for mut branch in super::super::anchored_integer_branches(&integers, source_path, target, false)
    {
        branch.role = match branch.role {
            "record_integer_numeric" => "source_owned_integer_numeric",
            "record_integer_decimal" => "source_owned_integer_decimal",
            _ => return Err(invalid("unexpected source-owned integer branch")),
        };
        branch.predicate["source_ancestors"] = json!(ancestry);
        branch.predicate["inferred_values"] = json!(false);
        output.push(branch);
    }
    for value in optional_array(node, "timestamps")? {
        let pair: crate::conversion::RecordTimestamp = serde_json::from_value(value.clone())?;
        for (index, (field, destination)) in
            pair.sources().into_iter().zip(pair.targets()).enumerate()
        {
            let mut predicate = super::super::owned_projection_metadata(
                super::super::OwnedProjection::Timestamp(&pair, index),
                source_path,
            );
            predicate["source_ancestors"] = json!(ancestry);
            predicate["transformation"] = json!("copy_validated_supplied_timestamp");
            predicate["inferred_values"] = json!(false);
            output.push(RecordProjectionBranch {
                field: format!("{source_path}.{field}"),
                target: format!("{target}.{destination}"),
                role: "source_owned_timestamp",
                predicate,
            });
        }
    }
    for constant in optional_array(node, "constants")? {
        let when = match constant.get("when_present") {
            None | Some(Value::Null) => None,
            Some(value) => Some(
                value
                    .as_str()
                    .ok_or_else(|| invalid("constant source condition malformed"))?,
            ),
        };
        let field = when
            .map(|name| format!("{source_path}.{name}"))
            .unwrap_or_else(|| source_path.into());
        output.push(RecordProjectionBranch {
            field:field.clone(),target:format!("{target}.{}",text(constant,"target")?),role:"source_owned_constant",
            predicate:json!({"source_ancestors":ancestry,"source_encoding":"source_presence",
                "target_encoding":"scalar_text","transformation":"declared_constant_when_source_present",
                "constant":text(constant,"value")?,"when_source_present":field,"inferred_values":false}),
        });
    }
    for value in optional_array(node, "enumerations")? {
        let rule: EnumerationRule = serde_json::from_value(value.clone())?;
        if rule.native_detail.is_some() {
            return Err(invalid("record enum native detail unsupported"));
        }
        let id = format!("{source_path}.{}", rule.source_field);
        let label = format!("{source_path}.{}", rule.source_label_field);
        output.extend([
            RecordProjectionBranch {field:id.clone(),target:rule.target_path.clone(),role:"source_owned_enum_known",
                predicate:json!({"source_ancestors":ancestry,"source_encoding":"exact_unsigned_integer",
                    "target_encoding":"scalar_text","transformation":"pinned_finite_mapping",
                    "in":rule.known_values.iter().map(|v|v.source_id).collect::<Vec<_>>(),
                    "known_values":rule.known_values,"paired_label":label,"meaning":rule.meaning,
                    "caption_validation":"pinned_source_enum"})},
            RecordProjectionBranch {field:id.clone(),target:rule.target_unmapped_path.clone(),role:"source_owned_enum_unmapped",
                predicate:json!({"source_ancestors":ancestry,"source_encoding":"exact_unsigned_integer",
                    "target_encoding":"exact_reported_number","transformation":"retain_unmapped_code",
                    "in":rule.unmapped_codes().collect::<Vec<_>>(),"paired_label":label,"meaning":rule.meaning,
                    "require_other_label":rule.require_other_label,
                    "caption_validation":"pinned_source_enum_or_source_specific_other"})},
            RecordProjectionBranch {field:label,target:rule.target_label_path.clone(),role:"source_owned_enum_label",
                predicate:json!({"source_ancestors":ancestry,"source_encoding":"scalar_text","target_encoding":"scalar_text",
                    "transformation":"no_text_rewriting","paired_id":id,"meaning":rule.meaning,
                    "caption_validation":"pinned_source_enum_or_source_specific_other",
                    "id_absent":"preserve_label_without_inference_subject_to_target_constraints"})},
        ]);
    }
    Ok(())
}

#[cfg(test)]
mod timestamp_export_tests {
    use super::*;
    #[test]
    fn timestamp_rows_keep_pair_agreement_units_presence_and_owner_paths() -> Result<(), Error> {
        let node = json!({"timestamps":[{"source_field":"start_time","source_datetime_field":"start_time_dt","target_millis":"started_millis","target_datetime":"started_dt"}]});
        let ancestry = [json!({"path":"traffic","object":"network_traffic","array":false})];
        let mut output = Vec::new();
        append(
            &node,
            "traffic",
            "event.ecspect.observation",
            &ancestry,
            &mut output,
        )?;
        assert_eq!(output.len(), 2);
        for (i, row) in output.iter().enumerate() {
            assert_eq!(
                row.field,
                if i == 0 {
                    "traffic.start_time"
                } else {
                    "traffic.start_time_dt"
                }
            );
            assert_eq!(
                row.target,
                if i == 0 {
                    "event.ecspect.observation.started_millis"
                } else {
                    "event.ecspect.observation.started_dt"
                }
            );
            assert_eq!(row.role, "source_owned_timestamp");
            let p = &row.predicate;
            assert_eq!(p["source_ancestors"], json!(ancestry));
            assert_eq!(
                p["source_encoding"],
                json!({"kind":"paired_timestamp_millis","epoch_field":"traffic.start_time","datetime_field":"traffic.start_time_dt"})
            );
            assert_eq!(
                p["target_encoding"],
                if i == 0 { "signed_i64" } else { "scalar_text" }
            );
            assert_eq!(p["agreement"], "same_exact_instant_when_both_present");
            assert_eq!(p["missing_partner"], "not_synthesized");
            assert_eq!(p["epoch_unit"], "milliseconds");
            assert_eq!(p["datetime_output"], "original_text_with_offset");
            assert_eq!(p["inferred_values"], false);
            assert_eq!(p["submillisecond_precision"], "refused_unless_zero");
        }
        Ok(())
    }
}

#[cfg(test)]
mod wide_integer_export_tests {
    use super::*;
    #[test]
    fn wide_integer_branches_keep_exclusive_representations_and_original_units() -> Result<(), Error>
    {
        let node = json!({"integers":[{"source":"duration_secs","target":"duration_seconds","decimal":{"target":"duration_seconds_decimal","max_bytes":128}}]});
        let ancestry = [json!({"path":"traffic.timespan","object":"timespan","array":false})];
        let mut output = Vec::new();
        append(
            &node,
            "traffic.timespan",
            "event.ecspect.observation.timespan",
            &ancestry,
            &mut output,
        )?;
        assert_eq!(output.len(), 2);
        for (i, row) in output.iter().enumerate() {
            let p = &row.predicate;
            assert_eq!(row.field, "traffic.timespan.duration_secs");
            assert_eq!(
                row.role,
                if i == 0 {
                    "source_owned_integer_numeric"
                } else {
                    "source_owned_integer_decimal"
                }
            );
            assert_eq!(p["source_ancestors"], json!(ancestry));
            assert_eq!(p["source_domain"], "unbounded_integer");
            assert_eq!(p["representations"], "exclusive_numeric_or_decimal");
            assert_eq!(p["max_decimal_bytes"], 128);
            assert_eq!(p["unit_conversion"], "none");
            assert_eq!(p["fraction"], "refused");
            assert_eq!(p["inferred_values"], false);
            assert_eq!(
                p["when"],
                if i == 0 {
                    "fits_signed_64_bit"
                } else {
                    "outside_signed_64_bit"
                }
            );
            assert_eq!(
                p["alternative_must_be_absent"],
                if i == 0 {
                    "event.ecspect.observation.timespan.duration_seconds_decimal"
                } else {
                    "event.ecspect.observation.timespan.duration_seconds"
                }
            );
        }
        assert_eq!(
            output[0].target,
            "event.ecspect.observation.timespan.duration_seconds"
        );
        assert_eq!(
            output[1].target,
            "event.ecspect.observation.timespan.duration_seconds_decimal"
        );
        Ok(())
    }
}
