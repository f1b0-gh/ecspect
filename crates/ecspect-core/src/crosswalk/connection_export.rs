//! Detailed branches of the compiled connection constructors.
use super::*;
use crate::conversion::{ConnectionRecordGroup, EVIDENCE_LINK, EVIDENCE_OWNER};

const ENTITY: &str = "entity.target";

pub(super) fn branches(
    group: &ConnectionRecordGroup,
    proxy_source: bool,
) -> Result<Vec<RecordProjectionBranch>, Error> {
    group.check()?;
    let scope = group.scope()?;
    let source_root = scope.source;
    let observation = scope.observation;
    let network = scope.network;
    let mut rows = Vec::new();
    let mut add = |member: &str, target: String, role, predicate| {
        rows.push(RecordProjectionBranch {
            field: if member.is_empty() {
                source_root.into()
            } else {
                format!("{source_root}.{member}")
            },
            target,
            role,
            predicate,
        });
    };
    add(
        "",
        observation.into(),
        "observation",
        json!({"allocation":"append_one_observation_when_source_present"}),
    );
    add(
        "",
        format!("{observation}.network_ref"),
        "reference",
        json!({"reference_key":"network_ref","points_to":network,"when":"original_network_exists_or_native_carrier_written"}),
    );
    if proxy_source {
        add(
            "",
            format!("{observation}.proxy_ref"),
            "reference",
            json!({
                "reference_key":"proxy_ref", "points_to":"related",
                "when":"reported_proxy_present_and_original_server_witness_agrees",
                "variant":"proxy_address",
            }),
        );
    }
    for (source, target) in [
        ("boundary", "boundary_label"),
        ("direction", "direction_label"),
        ("protocol_ver", "protocol_version_label"),
        ("flag_history", "flag_history"),
    ] {
        add(
            source,
            format!("{observation}.{target}"),
            "value",
            json!({"transformation":"copy_text"}),
        );
    }
    for (source, mapping, target, unmapped, reference) in [
        (
            "boundary_id",
            "boundary_values",
            format!("{observation}.boundary"),
            "boundary_unmapped_code",
            None,
        ),
        (
            "direction_id",
            "direction_values",
            format!("{network}.direction"),
            "direction_unmapped_code",
            Some("direction_ref"),
        ),
        (
            "protocol_ver_id",
            "protocol_version_values",
            format!("{network}.type"),
            "protocol_version_unmapped_code",
            Some("protocol_version_ref"),
        ),
    ] {
        let values = group.records[mapping]
            .as_object()
            .ok_or_else(|| invalid("connection enum mapping missing"))?;
        let codes = values
            .keys()
            .map(|key| {
                key.parse::<u64>()
                    .map_err(|_| invalid("connection enum code is not unsigned"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        add(
            source,
            target.clone(),
            "enum_known",
            json!({"known_values":values}),
        );
        if let Some(key) = reference {
            add(
                source,
                format!("{observation}.{key}"),
                "reference",
                json!({"reference_key":key,"points_to":target,"codes":codes}),
            );
        }
        let mut predicate = json!({"codes":[0,99]});
        if source == "direction_id" {
            predicate["network_direction"] = json!("must_be_absent");
            add(
                source,
                format!("{observation}.direction_local"),
                "enum_local",
                json!({"codes":[4],"constant":true,"network_direction":"must_be_absent"}),
            );
        } else if source == "protocol_ver_id" {
            predicate["network_type"] = json!("must_be_absent");
        }
        add(
            source,
            format!("{observation}.{unmapped}"),
            "enum_unmapped",
            predicate,
        );
    }
    for (source, target, key, transformation) in [
        (
            "community_uid",
            "community_id",
            "community_uid_ref",
            "copy_text",
        ),
        (
            "protocol_name",
            "transport",
            "protocol_name_ref",
            "copy_text",
        ),
        (
            "protocol_num",
            "iana_number",
            "protocol_num_ref",
            "exact_integer_to_decimal_text",
        ),
    ] {
        let target = format!("{network}.{target}");
        add(
            source,
            target.clone(),
            "carrier",
            json!({"transformation":transformation}),
        );
        add(
            source,
            format!("{observation}.{key}"),
            "reference",
            json!({"reference_key":key,"points_to":target}),
        );
    }
    add(
        "tcp_flags",
        format!("{observation}.tcp_flags"),
        "integer",
        json!({"minimum":i64::MIN,"maximum":i64::MAX}),
    );
    add(
        "tcp_flags",
        format!("{observation}.tcp_flags_decimal"),
        "integer_decimal",
        json!({"outside_signed_i64":true,"max_bytes":32766}),
    );
    add(
        "uid",
        ENTITY.into(),
        "connection_owner",
        json!({"allocation":"new_connection_entity","scope":{"field":"entity.target.ecspect.context.role","value":scope.connection_role}}),
    );
    add(
        "uid",
        format!("{ENTITY}.id"),
        "connection_id",
        json!({"transformation":"copy_text"}),
    );
    for (key, target) in [
        ("connection_owner_ref", ENTITY),
        ("uid_ref", "entity.target.id"),
    ] {
        add(
            "uid",
            format!("{observation}.{key}"),
            "reference",
            json!({"reference_key":key,"points_to":target}),
        );
    }
    add(
        "session",
        ENTITY.into(),
        "session_owner",
        json!({"allocation":"new_session_entity","scope":{"field":"entity.target.ecspect.context.role","value":scope.session_role},"constant_type":["session"]}),
    );
    add(
        "session",
        format!("{observation}.session.session_ref"),
        "reference",
        json!({"reference_key":"session.session_ref","points_to":ENTITY}),
    );
    for member in ["uid", "uuid", "uid_alt", "credential_uid"] {
        let (target, role, predicate) = match member {
            "uid" | "uuid" => (
                "entity.target.id",
                "session_id",
                json!({"layout":"scalar_unless_both_identifiers_are_present_and_distinct","equality":"exact_text","distinct_positions":{"uid":0,"uuid":1}}),
            ),
            "uid_alt" => (
                "entity.target.raw.uid_alt",
                "session_alternate",
                json!({"transformation":"copy_text"}),
            ),
            _ => (
                "entity.target.relationships.depends_on.entity.id",
                "session_credential",
                json!({"transformation":"singleton_text_array","value_pointer_suffix":"/0"}),
            ),
        };
        let source = format!("session.{member}");
        add(&source, target.into(), role, predicate);
        let key = format!("session.{member}_ref");
        add(
            &source,
            format!("{observation}.{key}"),
            "reference",
            json!({"reference_key":key,"points_to":target}),
        );
    }
    for (source, target, transformation) in [
        ("issuer", "issuer", "copy_text"),
        ("terminal", "terminal", "copy_text"),
        ("expiration_reason", "expiration_reason", "copy_text"),
        ("is_mfa", "mfa_used", "copy_boolean"),
        ("is_remote", "is_remote", "copy_boolean"),
        ("is_vpn", "is_vpn", "copy_boolean"),
    ] {
        add(
            &format!("session.{source}"),
            format!("{observation}.session.{target}"),
            "value",
            json!({"transformation":transformation}),
        );
    }
    for base in ["created_time", "expiration_time"] {
        for (suffix, target_suffix, partner_suffix, encoding) in [
            ("", "_millis", "_dt", "signed_i64_milliseconds"),
            ("_dt", "_dt", "", "original_datetime_text"),
        ] {
            add(
                &format!("session.{base}{suffix}"),
                format!("{observation}.session.{base}{target_suffix}"),
                "timestamp",
                json!({"paired_source":format!("{source_root}.session.{base}{partner_suffix}"),"encoding":encoding,"missing_partner":"not_synthesized"}),
            );
        }
    }
    add(
        "session.count",
        format!("{observation}.session.identical_count_decimal"),
        "integer_text",
        json!({"transformation":"exact_integer_to_decimal_text","max_bytes":32766}),
    );
    if scope.is_evidence() {
        rows.extend([
            RecordProjectionBranch {
                field: "query_evidence".into(),
                target: EVIDENCE_OWNER.into(),
                role: "evidence_owner",
                predicate: json!({"partial_object":true,"query_type_id":7,"sole_child":"connection_info",
                    "transformation":"construct_linked_query_evidence_owner"}),
            },
            RecordProjectionBranch {
                field: source_root.into(),
                target: format!("{EVIDENCE_OWNER}.connection_info_ref"),
                role: "evidence_link",
                predicate: json!({"points_to": observation, "parent_query_type_id": 7}),
            },
            RecordProjectionBranch {
                field: "query_evidence.query_type_id".into(),
                target: format!("{EVIDENCE_OWNER}.reported_type_id"),
                role: "value",
                predicate: json!({"equals": 7, "when": "query_evidence.connection_info_present"}),
            },
            RecordProjectionBranch {
                field: "query_evidence.query_type".into(),
                target: format!("{EVIDENCE_OWNER}.reported_type_label"),
                role: "value",
                predicate: json!({"transformation": "copy_text", "when": "query_evidence.connection_info_present"}),
            },
        ]);
    }
    Ok(rows)
}

pub(super) fn metadata(
    group: &ConnectionRecordGroup,
    branch: &RecordProjectionBranch,
    attribute: &Value,
    reference: &Value,
    source_class: &str,
    proxy_source: bool,
) -> Result<Value, Error> {
    group.check()?;
    let scope = group.scope()?;
    let source_root = scope.source;
    if attribute["is_array"] == true {
        return Err(invalid("connection source members must be scalar"));
    }
    let mut out = json!({
        "operation":"connection_records","group_id":group.id,"meaning":group.meaning,
        "role":branch.role,"predicate":branch.predicate,"source_form":"scalar",
        "source_constraints":attribute,"source_requirement":attribute["requirement"],
        "source_form_deprecated":attribute.get("@deprecated"),
        "atomic":true,"source_absent_existing_context":"preserved",
        "unknown_source_members":"refused_with_occurrence_path","other_source_attributes":"reported_unconverted",
        "original_context_validation":"complete_selected_native_plan","target_validation":"complete_selected_native_plan",
        "equal_identifiers_across_owners":"never_merged","original_input_retry":"deterministic",
        "publication_idempotency":"not_established","authentication":"not_established","variable_data_budget_bytes":1048576,
        "preconditions":{"source_sha256":"caller_supplied_original_bytes","context_sha256":"caller_supplied_original_bytes","changed_context_with_old_hash":"refused"},
        "existing_network_carriers":"exact_value_agreement_or_atomic_refusal",
        "absent_optional_members":"preserve_existing_context_without_new_member_reference",
        "network_inference":"none_from_boundary_or_protocol_name_or_number",
        "context_relocations":{"existing_scalar_entity":"wrap_as_first_array_element_if_appending","reference_rewriting":"none","invalidated_native_relation":"atomic_refusal"},
        "session_identity":{"owner":"new_session_entity","existing_equal_identifiers":"not_reused","uid_uuid":"scalar_if_one_or_equal_else_ordered_uid_uuid_array","comparison":"exact_text","missing_identifiers":"not_synthesized","credential":"depends_on_of_new_session_not_new_credential_owner"}
    });
    if proxy_source {
        out["endpoint_identity"] = json!({
            "owners":["related"], "variant":"proxy_address",
            "association":"ecspect.target.network_proxy.primary_ref",
            "anchor":"original_ip_or_hostname", "port_only":"insufficient",
            "native_endpoint_port":{
                "when":"reported_port_present_and_related_layout_is_native_endpoint",
                "binding":"reciprocal_endpoint_observation_port_ref",
                "comparison":"exact_unsigned_16_bit",
            },
            "when":"proxy_connection_info_and_proxy_present",
        });
    } else if scope.is_evidence() {
        out["original_context_validation"] =
            json!("evidence_info_classification_and_vacant_evidence_slot");
        out["source_association"] = json!({
            "owner": "query_evidence", "query_type_id": 7, "target": EVIDENCE_OWNER
        });
        if branch.role == "evidence_owner" {
            out["owner_constraints"] =
                reference["objects"]["query_evidence"]["constraints"].clone();
        }
    } else if scope.is_endpointless(source_class) {
        out["source_absent_existing_context"] = json!("refused_required_source_object_missing");
        out["original_context_validation"] =
            json!("original_source_classification_then_complete_target");
        out["source_association"] = json!({
            "source_class": source_class, "authority": "original_context_source_schema_classification",
            "source_endpoints_declared": false,
        });
    } else if !scope.is_proxy() {
        out["endpoint_identity"] = json!({"owners":["source","destination"],"anchor":"original_ip_or_hostname","supplied_port":"must_agree","port_only":"insufficient","nat_or_swapped_peer_inference":"none","when":"connection_info_present"});
    }
    if branch.role == "reference" {
        let key = branch.predicate["reference_key"]
            .as_str()
            .ok_or_else(|| invalid("connection reference key missing"))?;
        let name = group.records["bindings"][key]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid("connection reference binding missing"))?;
        let target = branch.predicate["points_to"]
            .as_str()
            .ok_or_else(|| invalid("connection reference target missing"))?;
        out["binding"] = json!({"name":name,"source":branch.target,"target":target,"encoding":"canonical_json_pointer","owner":"new_connection_observation","target_occurrence":if key.starts_with("session.") {"new_session_entity"} else if matches!(key,"connection_owner_ref"|"uid_ref") {"new_connection_entity"} else if key=="proxy_ref" {"original_related_proxy_address"} else {"validated_network_carrier"}});
    }
    if branch.role == "evidence_link" {
        out["binding"] = json!({
            "name": EVIDENCE_LINK, "source": branch.target, "target": scope.observation,
            "encoding": "canonical_json_pointer", "owner": "new_query_evidence",
            "target_occurrence": "new_connection_observation"
        });
    }
    for (id, label) in [
        ("boundary_id", "boundary"),
        ("direction_id", "direction"),
        ("protocol_ver_id", "protocol_ver"),
    ] {
        if branch.field == format!("{source_root}.{id}")
            || branch.field == format!("{source_root}.{label}")
        {
            let values = reference["objects"]["network_connection_info"]["attributes"][id]["enum"]
                .as_object()
                .filter(|values| !values.is_empty())
                .ok_or_else(|| invalid("connection source enum reference missing"))?;
            out["source_enum"] = json!(values);
            out["enum_pair"] = json!({"id":format!("{source_root}.{id}"),"label":format!("{source_root}.{label}"),
                "other_requires_nonblank_label":true,"provided_known_label":"must_agree_with_pinned_caption"});
        }
    }
    if branch.role == "timestamp" {
        out["timestamp_validation"] = json!({"paired_values":"same_instant","utc_years":[1,9999],"submillisecond_precision":"refused_unless_zero","unknown_offset":"refused","leap_second":"refused","offset_text":"preserved"});
    }
    Ok(out)
}

#[cfg(test)]
#[path = "connection_export_tests.rs"]
mod tests;

/// Container authority comes from the verified compiled selection and its members.
/// Raw dictionary leaves retain that selection authority, never an invented ECS leaf.
fn describe_target(
    group: &ConnectionRecordGroup,
    path: &str,
    branches: &[RecordProjectionBranch],
    authorities: &std::collections::BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
) -> Result<(String, Vec<String>, Value), Error> {
    let scope = group.scope()?;
    if path == "entity.target.raw.uid_alt" {
        let carrier = ecs
            .field_provenance("entity.target.raw", inputs)?
            .ok_or_else(|| invalid("session raw keyword carrier missing"))?;
        if !matches!(carrier["type"].as_str(), Some("object" | "flattened")) {
            return Err(invalid("session raw keyword carrier must admit objects"));
        }
        return Ok((
            "keyword".into(),
            Vec::new(),
            json!({
                "path":path,"type":"keyword","kind":"compiled_native_raw_keyword",
                "leaf":path,"ecs_carrier":carrier,"role":scope.session_role,
                "selection_authority":"verified_compiled_preparation_receipt"
            }),
        ));
    }
    if [scope.observation, scope.network, ENTITY].contains(&path)
        || scope.is_evidence() && path == EVIDENCE_OWNER
        || scope.is_proxy() && path == "related"
    {
        let prefix = format!("{path}.");
        let session_binding = format!("{}.session.binding", scope.observation);
        let mut members = branches
            .iter()
            .filter(|r| r.target.starts_with(&prefix))
            .map(|r| r.target.as_str())
            .collect::<BTreeSet<_>>();
        if path == ENTITY {
            members.extend(["entity.target.ecspect.context.role", "entity.target.type"]);
        } else if path == scope.observation {
            members.insert(&session_binding);
        } else if path == "related" {
            members.insert("related.ecspect.proxy.context");
        } else if path == EVIDENCE_OWNER {
            members.insert("ecspect.target.query.source_evidence.child");
        }
        let mut definitions = BTreeSet::new();
        let mut descriptions = Vec::new();
        for member in members {
            let (_, modules, info) =
                describe_target(group, member, branches, authorities, ecs, inputs)?;
            definitions.extend(modules);
            descriptions.push(info);
        }
        let mut kind = "object".to_owned();
        if authorities.contains_key(path) || ecs.field_provenance(path, inputs)?.is_some() {
            let (direct_kind, modules) = record_field_authority(path, authorities, ecs, inputs)?;
            kind = direct_kind;
            definitions.extend(modules);
        }
        if !matches!(kind.as_str(), "object" | "nested") {
            return Err(invalid("connection container authority must be an object"));
        }
        let definitions = definitions.into_iter().collect::<Vec<_>>();
        return Ok((
            kind.clone(),
            definitions.clone(),
            json!({
                "path":path,"type":kind,"nickel_definitions":definitions,
                "selection_authority":"verified_compiled_preparation_receipt","members":descriptions
            }),
        ));
    }
    let (kind, definitions) = record_field_authority(path, authorities, ecs, inputs)?;
    let info = json!({"path":path,"type":kind,"nickel_definitions":definitions,
        "ecs_reference":ecs.field_provenance(path, inputs)?});
    Ok((kind, definitions, info))
}

pub(super) fn target_authority(
    group: &ConnectionRecordGroup,
    branch: &RecordProjectionBranch,
    branches: &[RecordProjectionBranch],
    authorities: &std::collections::BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
    context: &mut Value,
) -> Result<(String, Vec<String>), Error> {
    let scope = group.scope()?;
    let describe = |path: &str| describe_target(group, path, branches, authorities, ecs, inputs);
    let (kind, definitions, info) = describe(&branch.target)?;
    if branch.target == "entity.target.raw.uid_alt" {
        context["raw_leaf_authority"] = info;
    } else if matches!(
        branch.role,
        "observation" | "connection_owner" | "session_owner" | "evidence_owner"
    ) {
        context["container_authority"] = info;
    }
    if let Some(target) = branch.predicate["points_to"].as_str() {
        context["binding_target_authority"] = describe(target)?.2;
    }
    let mut constants = Vec::new();
    if branch.field == format!("{}.uid", scope.source) {
        constants.push(
            json!({"when":"connection_uid_present","value":scope.connection_role,
            "authority":describe("entity.target.ecspect.context.role")?.2}),
        );
    }
    let session_source = format!("{}.session", scope.source);
    if branch.field == session_source || branch.field.starts_with(&format!("{session_source}.")) {
        let session_binding = format!("{}.session.binding", scope.observation);
        for (path, value) in [
            (
                "entity.target.ecspect.context.role",
                json!(scope.session_role),
            ),
            ("entity.target.type", json!(["session"])),
            (session_binding.as_str(), json!("target_session")),
        ] {
            constants.push(
                json!({"when":"session_present","value":value,"authority":describe(path)?.2}),
            );
        }
    }
    if !constants.is_empty() {
        context["generated_constants"] = json!(constants);
    }
    Ok((kind, definitions))
}
