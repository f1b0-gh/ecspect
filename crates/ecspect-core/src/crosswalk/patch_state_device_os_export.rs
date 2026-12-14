//! Export the Device OS values and their scoped host references.
use super::*;
use crate::conversion::fresh_records::patch_state_device_os_registry::{
    EVENT_LINK, OBSERVATION, SOURCE_OS, declaration,
};

pub(super) const ROLE: &str = "record_patch_state_device_os";

pub(super) fn branches(group: &FreshRecordGroup) -> Result<Vec<RecordProjectionBranch>, Error> {
    let contract = declaration(group)?.ok_or_else(|| invalid("Device OS declaration missing"))?;
    let observed = format!("{OBSERVATION}.os");
    let mut rows = vec![RecordProjectionBranch {
        field: SOURCE_OS.into(),
        target: observed.clone(),
        role: ROLE,
        predicate: json!({"partial_object":true,
            "at_least_one":["version","sp_name","sp_ver"]}),
    }];
    let mut add = |field: &str, target: String, predicate: Value| {
        rows.push(RecordProjectionBranch {
            field: format!("{SOURCE_OS}.{field}"),
            target,
            role: ROLE,
            predicate,
        });
    };
    for (scope, owner) in [("primary", "host.os"), ("target", "host.target.os")] {
        add(
            "name",
            format!("{owner}.name"),
            json!({"native_scope":scope,
            "reference":format!("{observed}.name_ref"),"encoding":"exact_text"}),
        );
        add(
            "version",
            format!("{owner}.version"),
            json!({"native_scope":scope,
            "reference":format!("{observed}.version_ref"),"encoding":"exact_text"}),
        );
        add(
            "type_id",
            format!("{owner}.type"),
            json!({"native_scope":scope,
            "reference":format!("{observed}.family_ref"),"codes":"mapped_families"}),
        );
    }
    for (source, field, predicate) in [
        (
            "name",
            "name_ref",
            json!({"encoding":"same_host_os_name_reference"}),
        ),
        (
            "version",
            "version_ref",
            json!({"encoding":"same_host_os_version_reference"}),
        ),
        (
            "type_id",
            "family_ref",
            json!({"codes":"mapped_families",
            "encoding":"same_host_os_family_reference"}),
        ),
        (
            "type_id",
            "unmapped_type_code",
            json!({"codes":[0,99],"encoding":"exact_integer"}),
        ),
        (
            "type_id",
            "specialization",
            json!({"codes":"mapped_specializations"}),
        ),
        (
            "type",
            "type_label",
            json!({"when":"independent_label_supplied","encoding":"exact_text"}),
        ),
        ("sp_name", "service_pack", json!({"encoding":"exact_text"})),
        (
            "sp_ver",
            "service_pack_version",
            json!({"encoding":"signed_long",
            "exclusive_with": "service_pack_version_decimal"}),
        ),
        (
            "sp_ver",
            "service_pack_version_decimal",
            json!({"encoding":"exact_integer_decimal",
            "max_bytes":32766,"when":"outside_signed_long","exclusive_with":"service_pack_version"}),
        ),
    ] {
        add(source, format!("{observed}.{field}"), predicate);
    }
    for branch in &mut rows {
        if branch.field == "device.os.type_id" {
            branch.predicate["vocabulary"] = contract.os_types.clone();
        }
    }
    Ok(rows)
}

pub(super) fn metadata(
    group: &FreshRecordGroup,
    branch: &RecordProjectionBranch,
    attribute: &Value,
) -> Value {
    json!({
        "operation": ROLE,
        "group_id": group.id,
        "meaning": group.meaning,
        "source_requirement": attribute["requirement"],
        "predicate": branch.predicate,
        "owner_reference": EVENT_LINK,
        "owner": OBSERVATION,
        "source_context": "device",
        "association": "all_supplied_device_identities_match_original_selected_host",
        "existing_target_values": "preserve_exact_matches_or_refuse",
        "hash_preconditions": "original_source_and_context_bytes",
        "atomic": true,
    })
}
