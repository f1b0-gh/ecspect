//! Export HTTP response values and their owning references as native CSV rows.

use super::*;
use crate::conversion::{
    FreshRecordGroup,
    fresh_records::reported_http_responses::{HEADERS, OBSERVATIONS, Role},
};
use std::collections::BTreeMap;

const OWNER: &str = "record_http_response_owner";
const HEADER_OWNERS: &str = "record_http_response_header_owners";
const REFERENCE: &str = "record_http_response_reference";
const FIELD: &str = "record_http_response_field";
const HEADER_FIELD: &str = "record_http_response_header_field";

fn name(role: Role) -> &'static str {
    match role {
        Role::Event => "event",
        Role::Proxy => "proxy",
    }
}

pub(super) fn branches(roles: &[Role]) -> Vec<RecordProjectionBranch> {
    let mut rows = Vec::new();
    for &role in roles {
        let owner = role.source();
        let scope = name(role);
        let root_ref = role.root_reference();
        let mut append = |source: &str, target: &str, kind, mut predicate: Value| {
            predicate["response_role"] = json!(scope);
            predicate["root_reference"] = json!(root_ref);
            predicate["root_binding"] = json!(format!("source_http_response_{scope}_source"));
            rows.push(RecordProjectionBranch {
                field: if source.is_empty() {
                    owner.into()
                } else {
                    format!("{owner}.{source}")
                },
                target: target.into(),
                role: kind,
                predicate,
            });
        };
        append(
            "",
            OBSERVATIONS,
            OWNER,
            json!({
                "source_encoding":"optional_singleton_object", "target_encoding":"native_object_occurrence",
                "required_members":["code"], "transformation":"append_separate_response_observation",
                "existing_role_reference":"refused_when_source_present",
            }),
        );
        append(
            "",
            root_ref,
            REFERENCE,
            json!({
                "target_encoding":"canonical_object_pointer",
                "transformation":"bind_response_to_declared_role_reference",
            }),
        );
        for (source, target, reference) in [
            ("code", "http.response.status_code", "code_ref"),
            ("body_length", "http.response.body.bytes", "body_length_ref"),
            ("length", "http.response.bytes", "length_ref"),
        ] {
            let pointer = format!("{OBSERVATIONS}.{reference}");
            let details = json!({
                "source_encoding":"exact_signed_64_bit_integer",
                "nonnegative":source != "code",
                "unit":if source == "code" {Value::Null} else {json!("byte")},
                "native_carrier":target, "value_reference":pointer,
                "binding":format!("source_http_response_{reference}"),
            });
            let mut value = details.clone();
            value["transformation"] = json!("copy_exact_integer");
            append(source, target, FIELD, value);
            let mut link = details;
            link["transformation"] =
                json!("reference_the_corresponding_value_in_the_same_response");
            append(source, &pointer, REFERENCE, link);
        }
        for (source, target, encoding, unit) in [
            ("status", "status_label", "scalar_text", Value::Null),
            ("message", "status_line", "scalar_text", Value::Null),
            (
                "latency",
                "latency_millis",
                "exact_signed_64_bit_integer",
                json!("millisecond"),
            ),
        ] {
            append(
                source,
                &format!("{OBSERVATIONS}.{target}"),
                FIELD,
                json!({
                    "source_encoding":encoding, "unit":unit,
                    "transformation":"copy_reported_value",
                }),
            );
        }
        let content_ref = format!("{OBSERVATIONS}.content_type_ref");
        let type_details = json!({
            "header_context":"content_type", "generated_header_name":"Content-Type",
            "value_reference":content_ref, "binding":"source_http_response_content_type_ref",
            "transformation":"preserve_reported_content_type_in_owned_header",
        });
        append(
            "content_type",
            &format!("{HEADERS}.value"),
            HEADER_FIELD,
            type_details.clone(),
        );
        append("content_type", &content_ref, REFERENCE, type_details);
        let headers_ref = format!("{OBSERVATIONS}.header_refs");
        let list = json!({
            "source_encoding":"ordered_object_array", "header_context":"http_header",
            "value_reference":headers_ref, "binding":"source_http_response_header_refs",
            "order":"preserve_reported_order_and_repeated_names",
            "presence":"retain_explicit_empty_array",
            "transformation":"append_one_owned_header_per_occurrence",
        });
        append("http_headers", HEADERS, HEADER_OWNERS, list.clone());
        append("http_headers", &headers_ref, REFERENCE, list);
        for member in ["name", "value"] {
            append(
                &format!("http_headers.{member}"),
                &format!("{HEADERS}.{member}"),
                HEADER_FIELD,
                json!({
                    "header_context":"http_header", "value_reference":headers_ref,
                    "transformation":"copy_reported_header_text",
                }),
            );
        }
    }
    rows
}

pub(super) fn metadata(
    group: &FreshRecordGroup,
    row: &RecordProjectionBranch,
    attribute: &Value,
) -> Value {
    json!({
        "operation":"reported_http_responses", "group_id":group.id, "meaning":group.meaning,
        "role":row.role, "predicate":row.predicate, "atomic":true,
        "source_form":if attribute["is_array"] == true {"array"} else {"scalar"},
        "source_requirement":attribute["requirement"],
        "unconverted_members":"reported_by_occurrence_path",
        "hash_preconditions":"original_source_and_context_bytes",
        "existing_http_occurrences":"preserve_values_and_order",
        "original_scalar_http":"wrap_unchanged_as_index_zero_and_validate_complete_candidate",
        "crossed_response_or_header_owner":"refused",
    })
}

pub(super) fn authority(
    row: &RecordProjectionBranch,
    branches: &[RecordProjectionBranch],
    fields: &BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
    context: &mut Value,
) -> Result<(String, Vec<String>), Error> {
    let role_reference = row.predicate["root_reference"]
        .as_str()
        .ok_or_else(|| invalid("reported HTTP response root reference missing"))?;
    let mut paths = BTreeSet::from([role_reference.to_owned(), format!("{OBSERVATIONS}.context")]);
    for key in ["value_reference", "native_carrier"] {
        if let Some(path) = row.predicate[key].as_str() {
            paths.insert(path.into());
        }
    }
    if row.predicate.get("header_context").is_some() || row.role == OWNER {
        paths.extend([format!("{HEADERS}.context"), format!("{HEADERS}.owner_ref")]);
    }
    let object = matches!(row.role, OWNER | HEADER_OWNERS);
    if row.role == OWNER {
        paths.extend(["native_ref", "response_ref"].map(|field| format!("{OBSERVATIONS}.{field}")));
        paths.extend(
            branches
                .iter()
                .filter(|member| {
                    member.predicate["response_role"] == row.predicate["response_role"]
                        && !matches!(member.role, OWNER | HEADER_OWNERS)
                })
                .map(|member| member.target.clone()),
        );
    }
    if row.role == HEADER_OWNERS {
        paths.extend(["name", "value"].map(|field| format!("{HEADERS}.{field}")));
    }
    if !object {
        paths.insert(row.target.clone());
    }

    let mut authorities = Vec::new();
    let mut definitions = BTreeSet::new();
    let mut target_kind = "object".to_owned();
    let mut target_definitions = Vec::new();
    for path in paths {
        let (kind, modules) = record_field_authority(&path, fields, ecs, inputs)?;
        let provenance = ecs.field_provenance(&path, inputs)?;
        authorities.push(json!({
            "path":path, "type":kind, "nickel_definitions":modules, "ecs_reference":provenance,
        }));
        definitions.extend(modules.iter().cloned());
        if path == row.target {
            target_kind = kind;
            target_definitions = modules;
        }
    }
    context["member_authorities"] = Value::Array(authorities);
    Ok((
        target_kind,
        if object {
            definitions.into_iter().collect()
        } else {
            target_definitions
        },
    ))
}
