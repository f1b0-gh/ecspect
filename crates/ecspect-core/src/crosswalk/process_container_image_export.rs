//! Export Image occurrence and native reference provenance for both Process roles.
use super::*;
use crate::conversion::process_container_projection::{
    self as container, process_container_image_path as path_facts,
    process_container_image_path_projection as path, process_container_image_projection as image,
    process_container_image_tag_projection as tags,
};

pub(super) const ROLE: &str = "record_fresh_process_container_image";

pub(super) fn append(
    rule: &container::Rule,
    source: &str,
    common: &Value,
    rows: &mut Vec<RecordProjectionBranch>,
) {
    if !rule.image_projection {
        return;
    }
    let source = format!("{source}.image");
    let observation = format!("{}.image", container::OBSERVATION);
    let native = format!("{}.image", container::POOL);
    let mut add = |source, target, conversion, reference: Option<Value>| {
        let mut predicate = common.clone();
        predicate["transformation"] = Value::String(conversion);
        if let Some(reference) = reference {
            predicate["member_reference"] = reference;
        }
        rows.push(RecordProjectionBranch {
            field: source,
            target,
            role: ROLE,
            predicate,
        });
    };
    add(
        source.clone(),
        format!("{observation}.uid_ref"),
        "construct_image_under_exact_container".into(),
        None,
    );
    for (member, reference, target, binding) in image::REFERENCES {
        let target = format!("{native}.{target}");
        let conversion = match member {
            "uid_numeric" => "exact_signed_long_decimal_same_or_distinct_id_slot",
            "uid" => "exact_keyword_copy_same_or_distinct_id_slot",
            "tag" => "preserve_ordinal_after_legacy_container_tag",
            _ => "exact_keyword_copy",
        };
        add(
            format!("{source}.{member}"),
            target.clone(),
            conversion.into(),
            Some(json!({
                "binding":binding,"path":format!("{observation}.{reference}"),"target":target,
                "within_native_reference":true,
            })),
        );
    }
    add(
        format!("{source}.labels"),
        format!("{observation}.atomic_labels"),
        "ordered_keyword_array".into(),
        None,
    );
    if rule.image_path {
        add(
            format!("{source}.path"),
            "file.path".into(),
            "copy_reported_path_into_independent_file".into(),
            Some(json!({
                "binding":path::BINDING,"path":format!("{observation}.path_ref"),
                "target":"file.path","required_file_role":path_facts::ROLE,
            })),
        );
    }
    if rule.image_tags {
        add(
            format!("{source}.tags"),
            format!("{observation}.tags.key_ref"),
            "ordered_tag_observations_preserve_empty_list".into(),
            None,
        );
        for (member, reference, binding, dictionary, owner) in [
            ("name", "key_ref", tags::KEY, "keys", "native_ref"),
            (
                "value",
                "value_ref",
                tags::VALUE,
                "values",
                "same_entry_key_ref",
            ),
            (
                "values",
                "values_refs",
                tags::VALUES,
                "values",
                "same_entry_key_ref",
            ),
        ] {
            add(
                format!("{source}.tags[].{member}"),
                format!("{observation}.tags.{reference}"),
                "dictionary_reference_preserves_source_tag_ordinal".into(),
                Some(json!({
                    "binding":binding,"path":format!("{observation}.tags.{reference}"),
                    "target":"container.labels","dictionary":dictionary,"within":owner,
                })),
            );
        }
    }
}
