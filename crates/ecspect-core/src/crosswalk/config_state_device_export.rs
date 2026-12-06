//! Export qualified Device members with their native owner and branch conditions.

use super::*;
use crate::conversion::{
    AnchoredLinkedRecord, FreshRecordGroup,
    fresh_records::config_state_device_registry::{
        DECLARATION_KEY, EVENT_LINK, IDENTITY, OBSERVATION, SOURCE,
    },
};

pub(super) const ROOT_ROLE: &str = "record_config_state_device_root";

pub(super) fn branches(group: &FreshRecordGroup) -> Result<Vec<RecordProjectionBranch>, Error> {
    let mut rows = vec![RecordProjectionBranch {
        field: SOURCE.into(),
        target: OBSERVATION.into(),
        role: ROOT_ROLE,
        predicate: json!({
            "transformation": "construct_or_verify_primary_device_observation",
            "source_required": true,
            "source_encoding": "singleton_device_object",
            "target_encoding": "native_observation_occurrence",
            "owner_reference": EVENT_LINK,
            "native_scope": "primary",
            "required_members": ["type_id"],
            "at_least_one_identity": IDENTITY,
        }),
    }];
    let mut member = |field: &str, target: String, role, mut predicate: Value| {
        predicate["owner"] = json!(OBSERVATION);
        predicate["owner_reference"] = json!(EVENT_LINK);
        predicate["native_scope"] = json!("primary");
        rows.push(RecordProjectionBranch {
            field: format!("{SOURCE}.{field}"),
            target,
            role,
            predicate,
        });
    };
    for (field, target, reference) in [
        ("uid", "host.id", "uid_ref"),
        ("hostname", "host.hostname", "hostname_ref"),
        ("name", "host.name", "name_ref"),
        ("ip", "host.ip", "ip_ref"),
        (
            "instance_uid",
            "cloud.instance.id",
            "identity_ref/instance_uid_ref",
        ),
        (
            "interface_uid",
            "entity.target.id",
            "identity_ref/interface_uid_ref",
        ),
        (
            "interface_name",
            "entity.target.name",
            "identity_ref/interface_name_ref",
        ),
    ] {
        member(
            field,
            target.into(),
            "record_device_identity",
            json!({
                "reference_chain": reference.split('/').collect::<Vec<_>>(),
                "comparison": if field == "ip" { "canonical_ip" } else { "exact_text" },
                "target": "new_carrier_or_exact_same_kind_fact_on_original_owner",
            }),
        );
    }
    let vocabulary = &group.records[DECLARATION_KEY]["native_types"];
    member(
        "type_id",
        "host.type".into(),
        "record_device_enum_known",
        json!({
            "codes": (1..=15).collect::<Vec<_>>(), "values_in_code_order": vocabulary,
            "value_reference": "type_ref", "existing_native_type": "exact_equal_or_refused",
        }),
    );
    member(
        "type_id",
        format!("{OBSERVATION}.unmapped_type_code"),
        "record_device_enum_unmapped",
        json!({
            "codes": [0, 99], "required_label_for": [99], "preserve_integer": true,
        }),
    );
    member(
        "type",
        "host.type".into(),
        "record_device_label_reference",
        json!({
            "when": "reported_label_equals_native_host_type", "value_reference": "type_label_ref",
        }),
    );
    member(
        "type",
        format!("{OBSERVATION}.reported_type_label"),
        "record_device_label",
        json!({
            "when": "reported_label_needs_independent_storage_or_exact_replay", "preserve_text": true,
        }),
    );
    member(
        "imei",
        format!("{OBSERVATION}.imei"),
        "record_device_imei",
        json!({
            "when": "no_existing_qualified_imei_reference", "preserve_text": true,
        }),
    );
    member(
        "imei",
        "host.id".into(),
        "record_device_imei_reference",
        json!({
            "when": "original_observation_has_exact_owned_imei_ref_to_host_id",
            "value_reference": "imei_ref", "preserve_text": true,
        }),
    );

    if let Some(value) = group.records[DECLARATION_KEY].get("hardware") {
        use crate::conversion::config_state_device::hardware::{Rules, TARGET};
        let rules: Rules = serde_json::from_value(value.clone())?;
        for field in &rules.fields {
            member(
                &format!("hw_info.{}", field.source),
                format!("{TARGET}.{}", field.target),
                "record_device_hardware_text",
                json!({"preserve_text":true,"existing":"equal_or_refused"}),
            );
        }
        if rules.processor_carriers {
            use crate::conversion::config_state_device::hardware::processor_carriers::GROUPS;
            for (source, target) in GROUPS {
                for (field, path, leaf) in [
                    ("model", "device.model.name", "model_ref"),
                    ("vendor_name", "device.vendor.name", "vendor_name_ref"),
                ] {
                    member(
                        &format!("hw_info.{source}.{field}"),
                        path.into(),
                        "record_device_processor_reference",
                        json!({"occurrence":format!("{TARGET}.{target}"), "value_reference":leaf,
                            "carrier_reference":"device_ref", "scope":"same_reported_occurrence",
                            "comparison":"exact_reported_text"}),
                    );
                }
            }
        }
        if rules.uuid_reference {
            member(
                "hw_info.uuid",
                crate::conversion::config_state_device::hardware::uuid::TARGET_FIELD.into(),
                "record_device_hardware_uuid_reference",
                json!({"binding":"host_hardware_hardware_uuid_ref", "value_reference":"uuid_ref",
                    "require":"exact_original_primary_host_id",
                    "unmatched":"unconverted_source_pointer"}),
            );
        }
        if let Some(rule) = &rules.architecture {
            member(
                &format!("hw_info.{}", rule.source),
                format!("{TARGET}.{}", rule.target),
                "record_device_enum_hardware",
                json!({"known_values":rule.known_values,
                    "caption_policy":"strict", "existing":"equal_or_refused"}),
            );
            member(
                &format!("hw_info.{}", rule.source),
                format!("{TARGET}.{}", rule.target_unmapped),
                "record_device_enum_hardware_reserved",
                json!({"codes":[0,99],
                    "required_label_for":[99], "existing":"equal_or_refused"}),
            );
            member(
                &format!("hw_info.{}", rule.source_label),
                format!("{TARGET}.{}", rule.target_label),
                "record_device_label_hardware",
                json!({"preserve_text":true, "derive_code":false}),
            );
        }
        for mut branch in
            anchored_integer_branches(&rules.integers, "device.hw_info", TARGET, false)
        {
            branch.predicate["owner"] = json!(OBSERVATION);
            branch.predicate["owner_reference"] = json!(EVENT_LINK);
            branch.predicate["native_scope"] = json!("primary");
            rows.push(branch);
        }
    }

    if let Some(records) = group.records[DECLARATION_KEY].get("hardware") {
        let rules: crate::conversion::config_state_device::hardware::Rules =
            serde_json::from_value(records.clone())?;
        let first_child = rows.len();
        anchored_child_export::branches(
            &rules.children,
            "device.hw_info",
            crate::conversion::config_state_device::hardware::TARGET,
            &[],
            true,
            &mut rows,
        );
        for branch in &mut rows[first_child..] {
            branch.predicate["owner"] = json!(OBSERVATION);
            branch.predicate["owner_reference"] = json!(EVENT_LINK);
            branch.predicate["native_scope"] = json!("primary");
        }
    }
    let attachments: Vec<AnchoredLinkedRecord> =
        serde_json::from_value(group.records[DECLARATION_KEY]["attachments"].clone())?;
    anchored_linked_export::branches(&attachments, (SOURCE, SOURCE), OBSERVATION, &[], &mut rows);
    Ok(rows)
}

pub(super) fn metadata(
    group: &FreshRecordGroup,
    branch: &RecordProjectionBranch,
    attribute: &Value,
    reference: &Value,
) -> Result<Value, Error> {
    let mut metadata = json!({
        "operation": DECLARATION_KEY, "group_id": group.id, "meaning": group.meaning,
        "role": branch.role, "predicate": branch.predicate, "source_requirement": attribute["requirement"],
        "source_form": if attribute["is_array"] == true { "array" } else { "scalar" },
        "source_form_deprecated": attribute["@deprecated"],
        "scope": "partial_native_projection", "atomic": true,
        "identity_witness_required": true,
        "hash_preconditions": "original_source_and_context_bytes",
        "unconverted_members": "reported_by_source_pointer",
    });
    if branch.role.starts_with("record_device_enum_") {
        metadata["source_enum"] = attribute["enum"].clone();
    }
    if branch.predicate.get("linked_ancestry").is_some() {
        anchored_linked_export::metadata(branch, reference, &mut metadata)?;
    }
    Ok(metadata)
}
