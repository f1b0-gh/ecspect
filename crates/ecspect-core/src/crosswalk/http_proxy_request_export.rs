//! Export the proxy request and the native authorities for its owned fields.

use super::*;
use crate::conversion::{FreshRecordGroup, fresh_records::reported_proxy_http_request::Placement};

const OBS: &str = "ecspect.target.http_request_observation";
const HEADERS: &str = "ecspect.target.http_request_source_header";
const OWNER: &str = "record_proxy_http_request_owner";
const FIELD: &str = "record_proxy_http_request_field";
const REFERENCE: &str = "record_proxy_http_request_reference";

pub(super) fn branches(placement: Placement) -> Vec<RecordProjectionBranch> {
    let source_root = placement.source();
    let mut rows = Vec::new();
    let mut add = |source: &str, target: &str, role, predicate| {
        rows.push(RecordProjectionBranch {
            field: if source.is_empty() {
                source_root.into()
            } else {
                format!("{source_root}.{source}")
            },
            target: target.into(),
            role,
            predicate,
        });
    };
    add(
        "",
        OBS,
        OWNER,
        json!({
            "source_encoding":"optional_singleton_object",
            "transformation":"append_owned_http_request_observation",
            "existing_request_owner":"atomic_refusal_when_source_present",
        }),
    );
    add(
        "",
        placement.target(),
        REFERENCE,
        json!({
            "transformation":"bind_to_constructed_request_observation",
        }),
    );
    for (source, target, field) in [
        ("uid", "http.request.id", "uid_ref"),
        ("http_method", "http.request.method", "method_ref"),
        ("referrer", "http.request.referrer", "referrer_ref"),
        ("body_length", "http.request.body.bytes", "body_length_ref"),
        ("length", "http.request.bytes", "length_ref"),
        ("version", "http.version", "version_ref"),
        ("user_agent", "user_agent.original", "user_agent_ref"),
    ] {
        let reference = format!("{OBS}.{field}");
        let mut predicate = json!({
            "value_reference":reference, "native_carrier":target,
            "transformation":"copy_reported_value",
        });
        if matches!(source, "body_length" | "length") {
            predicate["source_encoding"] = json!("nonnegative_exact_signed_64_bit_integer");
            predicate["unit"] = json!("byte");
        }
        if source == "http_method" {
            predicate["source_encoding"] = json!("pinned_case_sensitive_method");
        }
        add(source, target, FIELD, predicate.clone());
        predicate["transformation"] = json!("reference_the_corresponding_reported_value");
        add(source, &reference, REFERENCE, predicate);
    }
    add(
        "args",
        &format!("{OBS}.source_args"),
        FIELD,
        json!({
            "transformation":"copy_reported_arguments",
            "authority_paths":[format!("{OBS}.args_binding")],
            "args_binding":"source_arguments",
        }),
    );
    for member in ["name", "value"] {
        add(
            &format!("http_headers.{member}"),
            &format!("{HEADERS}.{member}"),
            FIELD,
            json!({"transformation":"copy_reported_header_text",
                "authority_paths":[format!("{OBS}.header_refs"),format!("{HEADERS}.owner_ref")]}),
        );
    }
    add(
        "http_headers",
        &format!("{OBS}.header_refs"),
        REFERENCE,
        json!({
            "transformation":"append_ordered_owned_header_references",
            "authority_paths":[format!("{HEADERS}.name"),format!("{HEADERS}.value"),format!("{HEADERS}.owner_ref")],
            "presence":"retain_explicit_empty_array",
            "multiplicity":"preserve_repeated_headers",
        }),
    );
    let url_ref = format!("{OBS}.url_ref");
    let url_authorities = json!([
        url_ref,
        "url.ecspect.http_request.owner_ref",
        "url.ecspect.http_request.context"
    ]);
    add(
        "url",
        &url_ref,
        REFERENCE,
        json!({
            "transformation":"attach_a_reported_url_occurrence",
            "authority_paths":url_authorities,
        }),
    );
    for (member, target) in [
        ("url_string", "full"),
        ("hostname", "domain"),
        ("domain", "registered_domain"),
        ("path", "path"),
        ("port", "port"),
        ("query_string", "query"),
        ("scheme", "scheme"),
        ("subdomain", "subdomain"),
        ("resource_type", "ecspect.details.resource_type"),
        ("categories", "ecspect.details.category_labels"),
    ] {
        add(
            &format!("url.{member}"),
            &format!("url.{target}"),
            FIELD,
            json!({
                "transformation":"copy_reported_url_member",
                "authority_paths":url_authorities,
            }),
        );
    }
    for (target, encoding, codes) in [
        ("kind", "named_category", Value::Null),
        ("unmapped_code", "retain_original_code", json!([0, 99])),
    ] {
        add(
            "url.category_ids",
            &format!("url.ecspect.details.categories.{target}"),
            FIELD,
            json!({
                "transformation":encoding, "source_code_filter":codes, "authority_paths":url_authorities,
                "presence":"retain_explicit_empty_array", "multiplicity":"preserve_order_and_repeated_codes",
            }),
        );
    }
    add(
        "x_forwarded_for",
        "related.ip",
        FIELD,
        json!({
            "transformation":"append_reported_missing_addresses_to_related_pool",
            "value_reference":format!("{OBS}.x_forwarded_for_refs"),
        }),
    );
    add(
        "x_forwarded_for",
        &format!("{OBS}.x_forwarded_for_refs"),
        REFERENCE,
        json!({
            "transformation":"bind_each_forwarded_occurrence_in_source_order",
            "native_carrier":"related.ip",
            "presence":"retain_explicit_empty_array",
            "multiplicity":"preserve_repeated_addresses_in_reference_array",
        }),
    );
    rows
}

pub(super) fn metadata(
    group: &FreshRecordGroup,
    row: &RecordProjectionBranch,
    attribute: &Value,
    placement: Placement,
) -> Value {
    json!({
        "operation":placement.declaration(),
        "group_id":group.id, "meaning":group.meaning, "role":row.role,
        "atomic":true, "predicate":row.predicate, "root_binding":placement.binding(),
        "root_reference":placement.target(), "owner_context":placement.role(),
        "source_form":if attribute["is_array"] == true {"array"} else {"scalar"},
        "source_requirement":attribute["requirement"],
        "hash_preconditions":"original_source_and_context_bytes",
        "unconverted_members":"reported_by_occurrence_path",
        "existing_scalar_pools":"wrap_original_occurrence_with_relocation_and_validate_before_commit",
    })
}

pub(super) fn authority(
    row: &RecordProjectionBranch,
    branches: &[RecordProjectionBranch],
    fields: &std::collections::BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
    context: &mut Value,
) -> Result<(String, Vec<String>), Error> {
    let owner = context["root_reference"]
        .as_str()
        .ok_or_else(|| invalid("missing HTTP request root authority"))?;
    let mut paths = BTreeSet::from([owner.to_owned(), format!("{OBS}.context")]);
    let object = row.role == OWNER;
    if object {
        paths.extend(["native_ref", "request_ref"].map(|field| format!("{OBS}.{field}")));
        paths.extend(
            branches
                .iter()
                .filter(|branch| branch.role != OWNER)
                .map(|branch| branch.target.clone()),
        );
    } else {
        paths.insert(row.target.clone());
    }
    for key in ["value_reference", "native_carrier"] {
        paths.extend(row.predicate[key].as_str().map(str::to_owned));
    }
    paths.extend(
        row.predicate["authority_paths"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned),
    );
    let mut authorities = Vec::new();
    let mut definitions = BTreeSet::new();
    let mut target_kind = "object".to_owned();
    let mut target_modules = Vec::new();
    for path in paths {
        let (kind, modules) = record_field_authority(&path, fields, ecs, inputs)?;
        authorities.push(json!({
            "path":path, "type":kind, "nickel_definitions":modules,
            "ecs_reference":ecs.field_provenance(&path, inputs)?,
        }));
        if object {
            definitions.extend(modules);
        } else if path == row.target {
            target_kind = kind;
            target_modules = modules;
        }
    }
    context["member_authorities"] = Value::Array(authorities);
    Ok((
        target_kind,
        if object {
            definitions.into_iter().collect()
        } else {
            target_modules
        },
    ))
}
