//! Metadata for complete source-owned record trees, including their value pools.
use super::*;
use crate::conversion::{SourceOwnedGroup, SourceOwnedOwner, SourceOwnedRoot};
#[path = "source_owned_values.rs"]
mod values;

fn text<'a>(node: &'a Value, key: &str) -> Result<&'a str, Error> {
    node[key]
        .as_str()
        .ok_or_else(|| invalid("source-owned export text missing"))
}
fn array<'a>(node: &'a Value, key: &str) -> Result<&'a [Value], Error> {
    node[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| invalid("source-owned export array missing"))
}
pub(super) fn is_container(role: &str) -> bool {
    matches!(role, "source_owned_collection" | "source_owned_object")
}
pub(super) fn branches(
    group: &SourceOwnedGroup,
    source: &Value,
    class: &str,
) -> Result<Vec<RecordProjectionBranch>, Error> {
    let mut output = Vec::new();
    append_owner(group, source, None, None, &[], &mut output)?;
    for root in &group.roots {
        append_owner(group, source, None, Some(root), &[], &mut output)?;
    }
    for owner in &group.owners {
        let ancestry = owner_ancestry(owner, source, class)?;
        append_owner(group, source, Some(owner), None, &ancestry, &mut output)?;
    }
    Ok(output)
}
fn owner_ancestry(
    owner: &SourceOwnedOwner,
    source: &Value,
    class: &str,
) -> Result<Vec<Value>, Error> {
    let mut definition = &source["classes"][class];
    let mut path = String::new();
    let mut ancestry = Vec::new();
    let mut object = "";
    for field in &owner.source_path {
        let attribute = &definition["attributes"][field];
        if attribute["type"] != "object_t" {
            return Err(invalid("source-owned export ancestor must be an object"));
        }
        object = text(attribute, "object_type")?;
        definition = &source["objects"][object];
        if !definition["attributes"].is_object() {
            return Err(invalid("source-owned export ancestor definition missing"));
        }
        if !path.is_empty() {
            path.push('.');
        }
        path.push_str(field);
        ancestry.push(
            json!({"path":path,"object":object,"array":attribute["is_array"]==true,
            "constraints":definition.get("constraints").cloned().unwrap_or_else(|| json!({}))}),
        );
    }
    if object != owner.source_object {
        return Err(invalid(
            "source-owned export owner differs from source ancestry",
        ));
    }
    Ok(ancestry)
}
fn append_owner(
    group: &SourceOwnedGroup,
    source: &Value,
    owner: Option<&SourceOwnedOwner>,
    root: Option<&SourceOwnedRoot>,
    ancestry: &[Value],
    output: &mut Vec<RecordProjectionBranch>,
) -> Result<(), Error> {
    let source_array = match group.records.get("source_array") {
        None => true,
        Some(value) => value
            .as_bool()
            .ok_or_else(|| invalid("source-owned source cardinality malformed"))?,
    };
    let (path, reference, binding, array_node) = match (owner, root) {
        (Some(owner), None) => (
            format!("{}.{}", owner.source_path.join("."), owner.source_field),
            owner.event_reference.as_str(),
            owner.event_binding.as_str(),
            source_array,
        ),
        (None, Some(root)) => (
            root.source_field.clone(),
            root.event_reference.as_str(),
            root.event_binding.as_str(),
            root.source_array,
        ),
        (None, None) => (
            group.source_field.clone(),
            text(&group.records, "event_reference")?,
            text(&group.records, "event_binding")?,
            source_array,
        ),
        (Some(_), Some(_)) => return Err(invalid("ambiguous export owner")),
    };
    let start = output.len();
    walk(
        group,
        &group.records,
        (
            &path,
            text(&group.records, "target_collection")?,
            array_node,
        ),
        ancestry,
        source,
        output,
    )?;
    let mut predicate = json!({"source_encoding":if array_node {"ordered_object_array"} else {"object"},"target_encoding":if array_node {"ordered_canonical_pointer_array"} else {"canonical_pointer"},
        "transformation":"generate_one_reference_per_source_occurrence","binding":binding,
        "points_to":group.records["target_collection"],"identity_inference":false});
    if owner.is_some() || !group.roots.is_empty() {
        predicate["source_ancestors"] = output
            .get(start)
            .ok_or_else(|| invalid("missing source-owned collection branch"))?
            .predicate["source_ancestors"]
            .clone();
    }
    output.push(RecordProjectionBranch {
        field: path.clone(),
        target: reference.into(),
        role: "source_owned_owner_references",
        predicate,
    });
    if owner.is_none() && !group.roots.is_empty() {
        let partition = json!({"source_field":path,"source_array":array_node,
            "event_reference":reference,"event_binding":binding});
        for branch in &mut output[start..] {
            branch.predicate["root_partition"] = partition.clone();
        }
    }
    if !array_node {
        output
            .get_mut(start)
            .ok_or_else(|| invalid("missing scalar root"))?
            .predicate["target_encoding"] = json!("one_native_object_in_shared_array");
    }
    if let Some(owner) = owner {
        // These are admission conditions, not conversion rows for the UID or parent.
        let mut conditions = serde_json::to_value(owner)?;
        conditions["identity_inference"] = json!(false);
        conditions["proof_inputs"] = json!("original_source_and_context_bytes");
        conditions["unmatched_native_owners"] = json!("preserved");
        conditions["projected_field_absent"] = json!("owner_not_projected");
        conditions["projected_field_null"] = json!("refused");
        for branch in &mut output[start..] {
            branch.predicate["owner_partition"] = conditions.clone();
        }
    }
    Ok(())
}
fn walk(
    group: &SourceOwnedGroup,
    node: &Value,
    (source_path, target, array_node): (&str, &str, bool),
    ancestors: &[Value],
    source: &Value,
    output: &mut Vec<RecordProjectionBranch>,
) -> Result<(), Error> {
    let owner = text(node, "source_object")?;
    let definition = &source["objects"][owner];
    if !definition["attributes"].is_object() {
        return Err(invalid("source-owned export owner missing"));
    }
    let mut ancestry = ancestors.to_vec();
    ancestry.push(json!({"path":source_path,"object":owner,"array":array_node,
        "constraints":definition.get("constraints").cloned().unwrap_or_else(|| json!({}))}));
    if let Some(omissions) = node
        .get("source_omissions")
        .filter(|value| value.as_array().is_some_and(|fields| !fields.is_empty()))
        && let Some(current) = ancestry.last_mut()
    {
        current["unconverted_members"] = omissions.clone();
    }
    if let Some(rules) = node
        .get("advisories")
        .filter(|v| v.as_array().is_some_and(|a| !a.is_empty()))
        && let Some(current) = ancestry.last_mut()
    {
        current["advisories"] = rules.clone();
    }
    output.push(RecordProjectionBranch {
        field: source_path.into(),
        target: target.into(),
        role: if array_node {
            "source_owned_collection"
        } else {
            "source_owned_object"
        },
        predicate: json!({"source_encoding":if array_node {"ordered_object_array"} else {"object"},
            "target_encoding":if array_node {"ordered_native_object_array"} else {"native_object"},
            "transformation":"construct_from_source_members","source_ancestors":ancestry}),
    });
    let target = if node["flatten"] == true {
        let anchor = text(node, "target")?;
        target
            .strip_suffix(&format!(".{anchor}"))
            .ok_or_else(|| invalid("flattened child anchor differs from owner"))?
    } else {
        target
    };
    values::append(node, source_path, target, &ancestry, output)?;
    if node["directory_manager"] == true {
        output.push(RecordProjectionBranch {
            field: format!("{source_path}.ldap_person.manager"),
            target: target.into(),
            role: "source_owned_object",
            predicate: json!({"source_encoding":"recursive_scalar_user",
                "target_encoding":"native_record_occurrence_tree",
                "transformation":"construct_from_source_members",
                "source_ancestors":ancestry, "scope":"related_manager",
                "reference":"related_manager_ref", "reciprocal_parent":"parent_ref",
                "matching":"original_reference_only", "repeated_ids":"distinct_occurrences"}),
        });
    }
    if let Some(geographic) = node.get("geographic").filter(|entry| !entry.is_null()) {
        let point = format!("{target}.{}", text(geographic, "point")?);
        for (member, axis) in [
            ("coordinates", None),
            ("lat", Some("latitude")),
            ("long", Some("longitude")),
        ] {
            let field = format!("{source_path}.{member}");
            output.push(RecordProjectionBranch {
                field: field.clone(), target: point.clone(), role: "source_owned_inline",
                predicate: json!({"source_ancestors":ancestry,
                    "source_encoding":if member == "coordinates" { "coordinate_array" } else { "coordinate_axis" },
                    "target_encoding":"geo_point", "when":"complete_coordinate_pair",
                    "ordered_axes":["longitude","latitude"],"agreement":"exact_when_both_source_forms_present",
                    "transformation":"preserve_original_number_tokens","inferred_values":false}),
            });
            if let Some(axis) = axis {
                output.push(RecordProjectionBranch {
                    field, target: format!("{target}.{}", text(geographic, axis)?), role: "source_owned_inline",
                    predicate: json!({"source_ancestors":ancestry,"source_encoding":"coordinate_axis",
                        "target_encoding":"exact_decimal_text","when":"opposite_axis_and_coordinate_array_absent",
                        "transformation":"preserve_original_number_token_as_text","inferred_values":false}),
                });
            }
        }
    }
    for field in array(node, "fields")? {
        let name = text(field, "source")?;
        let encoding = text(field, "encoding")?;
        let path = format!("{source_path}.{name}");
        let destination = format!("{target}.{}", text(field, "target")?);
        let dependencies = array(&group.records, "companions")?
            .iter()
            .filter(|d| d["owner"] == owner && d["companion"] == name)
            .map(|d| Ok(format!("{source_path}.{}", text(d, "primary")?)))
            .collect::<Result<Vec<_>, Error>>()?;
        let transformation = match encoding {
            "long_decimal" => "exact_signed_i64_to_decimal_text",
            "nonnegative_long" => "copy_exact_nonnegative_i64",
            "text_array" => "copy_exact_source_text_array",
            "exact_json" => "encode_exact_json_value_as_text",
            "exact_number" => "preserve_original_number_token_as_text",
            "ip" => "copy_reported_ip_address",
            "port" => "copy_exact_reported_transport_port",
            "boolean" => "copy_exact_source_boolean",
            "pinned_enum_code" => "copy_exact_source_enum_code",
            "pinned_enum_array" => "copy_ordered_pinned_enum_codes",
            "pinned_enum_text" => "copy_exact_source_enum_text",
            "text" | "url" => "copy_exact_source_text",
            _ => return Err(invalid("unknown source-owned field encoding")),
        };
        let mut predicate = json!({"source_ancestors":ancestry,"source_encoding":encoding,
            "transformation":transformation,
            "requires_source_fields":dependencies,"inferred_values":false});
        if let Some(policy) = field.get("url_policy") {
            let policy = policy
                .as_str()
                .ok_or_else(|| invalid("URL policy malformed"))?;
            if encoding != "url" || !matches!(policy, "untagged" | "observed_original") {
                return Err(invalid("URL policy differs from constructor"));
            }
            predicate["url_policy"] = json!(policy);
        }
        if encoding == "nonnegative_long" {
            predicate["numeric_domain"] = json!({"min":"0","max":"9223372036854775807"});
        }
        if encoding == "long_decimal" {
            predicate["numeric_domain"] =
                json!({"min":"-9223372036854775808","max":"9223372036854775807"});
        }
        if let Some(carrier) = field.get("carrier").and_then(Value::as_str) {
            predicate["binding"] = field["binding"].clone();
            predicate["carrier"] = json!(carrier);
            predicate["value_transformation"] = predicate["transformation"].clone();
            let scalar = field["carrier_shape"] == "scalar";
            if scalar {
                predicate["carrier_shape"] = json!("scalar");
            }
            let ordered = encoding == "text_array";
            predicate["transformation"] = json!(if ordered {
                "reference_each_exact_source_text_value_in_order"
            } else if scalar {
                "reference_exact_source_value_in_scalar"
            } else {
                "reference_exact_source_value_in_pool"
            });
            predicate["target_encoding"] = json!(if ordered {
                "canonical_pointer_array"
            } else {
                "canonical_pointer"
            });
            if ordered {
                predicate["repeated_values"] = json!("preserve_source_positions");
                predicate["empty_array"] = json!("preserve_explicit_presence");
            }
            output.push(RecordProjectionBranch {
                field: path.clone(),
                target: destination,
                role: "source_owned_reference",
                predicate: predicate.clone(),
            });
            predicate["transformation"] = json!(if scalar {
                "insert_absent_or_preserve_equal_scalar_refuse_conflict"
            } else {
                "append_or_reuse_exact_value_without_reindexing"
            });
            predicate["target_encoding"] = json!(if encoding == "url" {
                "url_original_text_in_object_occurrence"
            } else if encoding == "nonnegative_long" && scalar {
                "scalar_integer"
            } else if encoding == "nonnegative_long" {
                "integer_array_value"
            } else {
                "text_array_value"
            });
            output.push(RecordProjectionBranch {
                field: path,
                target: carrier.into(),
                role: "source_owned_carrier",
                predicate,
            });
        } else {
            predicate["target_encoding"] = json!(match encoding {
                "text_array" => "ordered_text_array",
                "exact_json" => "value_exact_json_text",
                "exact_number" => "exact_decimal_text",
                "ip" => "scalar_ip_address",
                "nonnegative_long" | "pinned_enum_code" | "port" => "scalar_integer",
                "pinned_enum_array" => "ordered_integer_array",
                "boolean" => "scalar_boolean",
                _ => "scalar_text",
            });
            output.push(RecordProjectionBranch {
                field: path,
                target: destination,
                role: "source_owned_inline",
                predicate,
            });
        }
    }
    if let Some(records) = node.get("scalar_attachments") {
        let records = records
            .as_array()
            .ok_or_else(|| invalid("scalar attachment array required"))?;
        for record in records {
            let field = format!("{source_path}.{}", text(record, "source")?);
            let pool = text(record, "target_collection")?;
            let predicate = json!({"source_ancestors":ancestry,"source_encoding":"text",
                "binding":text(record,"binding")?,
                "object_scope":record["scope"],
                "existing_target":"original_reference_with_exact_identity_and_scope",
                "target_without_source":"refused","same_id_elsewhere":"does_not_authorize_reuse"});
            output.push(RecordProjectionBranch {
                field: field.clone(),
                target: format!("{pool}.{}", text(record, "identity")?),
                role: "source_owned_scalar_attachment_identity",
                predicate: predicate.clone(),
            });
            output.push(RecordProjectionBranch {
                field,
                target: text(record, "reference")?.into(),
                role: "source_owned_scalar_attachment_reference",
                predicate,
            });
        }
    }
    if let Some(records) = node.get("linked_records") {
        let records: Vec<crate::conversion::AnchoredLinkedRecord> =
            serde_json::from_value(records.clone())?;
        anchored_linked_export::branches(&records, (owner, source_path), target, &ancestry, output);
    }
    for child in array(node, "children")? {
        walk(
            group,
            child,
            (
                &format!("{source_path}.{}", text(child, "source")?),
                &format!("{target}.{}", text(child, "target")?),
                child["array"]
                    .as_bool()
                    .ok_or_else(|| invalid("source-owned child cardinality missing"))?,
            ),
            &ancestry,
            source,
            output,
        )?;
    }
    Ok(())
}
pub(super) fn metadata(
    group: &SourceOwnedGroup,
    branch: &RecordProjectionBranch,
    attribute: &Value,
) -> Result<Value, Error> {
    if !attribute.is_object() || !attribute["type"].is_string() {
        return Err(invalid("source-owned export source attribute missing"));
    }
    let mut predicate = branch.predicate.clone();
    predicate["source_type"] = attribute["type"].clone();
    predicate["source_array"] = json!(attribute["is_array"] == true);
    if matches!(
        predicate["source_encoding"].as_str(),
        Some("pinned_enum_array" | "pinned_enum_text")
    ) {
        predicate["source_enum"] = attribute["enum"].clone();
    }
    predicate["required_when_parent_present"] = json!(attribute["requirement"] == "required");
    predicate["present"] = json!(true);
    predicate["null"] = json!(if predicate["source_encoding"] == "exact_json" {
        "preserved_as_json_value"
    } else {
        "refused"
    });
    let mut result = json!({"operation":"source_owned_record_tree","group_id":group.id,"meaning":group.meaning,
        "role":branch.role,"source_predicate":predicate,"owned_targets":group.owned_paths(),
        "source_absent":"leave_context_and_report_absent","source_validation":"all_members_types_and_object_constraints",
        "unknown_source_members":"refused","empty_collection":"preserved","physical_order":"source_array_order",
        "equal_records":"preserved","primitive_values":"may_share_storage_without_merging_records",
        "existing_collection":"preserve_valid_shared_pool",
        "selected_owner_reference_absent":"append_new_distinct_records",
        "selected_owner_reference_present":"verify_exact_projection_in_original_reference_order",
        "existing_pool_indices":"preserved","unlinked_equal_records":"refused","foreign_references":"refused",
        "owner_binding":branch.predicate.get("owner_partition").map(|owner| &owner["event_binding"]).unwrap_or(&group.records["event_binding"]),
        "owner_reference":branch.predicate.get("owner_partition").map(|owner| &owner["event_reference"]).unwrap_or(&group.records["event_reference"]),
        "target_validation":"complete_selected_native_plan_before_publication","complete_source_conversion":false});
    if let Some(root) = branch.predicate.get("root_partition") {
        result["owner_binding"] = root["event_binding"].clone();
        result["owner_reference"] = root["event_reference"].clone();
        result["selected_owner_reference_present"] =
            json!("verify_exact_projection_in_original_disjoint_canonical_append_order");
        result["reference_proof_inputs"] = json!("original_context_before_any_root_writes");
    }
    let source_array = branch
        .predicate
        .get("root_partition")
        .map_or(&group.records["source_array"], |root| &root["source_array"]);
    if source_array == false {
        result["physical_order"] = json!("single_source_object");
        result["empty_collection"] = Value::Null;
    }
    Ok(result)
}
pub(super) fn target_authority(
    branch: &RecordProjectionBranch,
    branches: &[RecordProjectionBranch],
    authorities: &std::collections::BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
) -> Result<(String, Vec<String>), Error> {
    if !is_container(branch.role) {
        return record_field_authority(&branch.target, authorities, ecs, inputs);
    }
    let prefix = format!("{}.", branch.target);
    let mut definitions = BTreeSet::new();
    for child in branches
        .iter()
        .filter(|b| !is_container(b.role) && b.target.starts_with(&prefix))
    {
        definitions.extend(record_field_authority(&child.target, authorities, ecs, inputs)?.1);
    }
    let kind = authorities
        .get(&branch.target)
        .map(|a| a.kind.as_str())
        .or_else(|| ecs.field_type(&branch.target))
        .unwrap_or("object");
    if !matches!(kind, "object" | "nested") || definitions.is_empty() {
        return Err(invalid(
            "source-owned object authority absent or non-object",
        ));
    }
    Ok((kind.to_owned(), definitions.into_iter().collect()))
}

#[cfg(test)]
mod numeric_export_tests {
    use super::*;
    #[test]
    fn numeric_branches_report_exact_domain_and_integer_encodings() -> Result<(), Error> {
        let group: SourceOwnedGroup = serde_json::from_value(json!({
        "id":"numeric_fixture","source_field":"traffic","meaning":"Constructor metadata fixture",
        "records":{"source_object":"counter_fixture","source_array":false,"target_collection":"event.ecspect.traffic_test",
        "event_reference":"event.reference","event_binding":"owner","companions":[],"children":[],"fields":[
            {"source":"bytes","target":"count_ref","encoding":"nonnegative_long","carrier":"network.bytes","binding":"count"},
            {"source":"missed","target":"missed","encoding":"nonnegative_long"}
        ]}}))?;
        let source = json!({"objects":{"counter_fixture":{"attributes":{"bytes":{"type":"long_t"},"missed":{"type":"long_t"}}}}});
        let branches = branches(&group, &source, "fixture")?;
        let mut roles = BTreeSet::new();
        for branch in branches
            .iter()
            .filter(|b| b.field == "traffic.bytes" || b.field == "traffic.missed")
        {
            let p = &branch.predicate;
            assert_eq!(
                p["numeric_domain"],
                json!({"min":"0","max":"9223372036854775807"})
            );
            assert_eq!(p["inferred_values"], false);
            match branch.role {
                "source_owned_inline" => {
                    assert_eq!(p["target_encoding"], "scalar_integer");
                    assert_eq!(p["transformation"], "copy_exact_nonnegative_i64");
                }
                "source_owned_reference" => {
                    assert_eq!(p["target_encoding"], "canonical_pointer");
                    assert_eq!(p["value_transformation"], "copy_exact_nonnegative_i64");
                }
                "source_owned_carrier" => {
                    assert_eq!(p["target_encoding"], "integer_array_value");
                    assert_eq!(p["value_transformation"], "copy_exact_nonnegative_i64");
                }
                _ => return Err(invalid("unexpected numeric export role")),
            }
            roles.insert(branch.role);
        }
        assert_eq!(
            roles,
            BTreeSet::from([
                "source_owned_inline",
                "source_owned_reference",
                "source_owned_carrier"
            ])
        );
        Ok(())
    }
}

#[cfg(test)]
mod scalar_carrier_export_tests {
    use super::*;
    #[test]
    fn scalar_carrier_metadata_does_not_claim_pool_append_or_reindexing() -> Result<(), Error> {
        for scalar in [false, true] {
            let mut field = json!({"source":"bytes","target":"bytes_ref","encoding":"nonnegative_long","carrier":"network.bytes","binding":"count"});
            if scalar {
                field["carrier_shape"] = json!("scalar");
            }
            let group: SourceOwnedGroup = serde_json::from_value(
                json!({"id":"scalar_fixture","source_field":"traffic","meaning":"Counter storage qualification","records":{"source_object":"network_traffic","source_array":false,"target_collection":"event.ecspect.traffic_observation","event_reference":"event.reference","event_binding":"owner","companions":[],"children":[],"fields":[field]}}),
            )?;
            let source =
                json!({"objects":{"network_traffic":{"attributes":{"bytes":{"type":"long_t"}}}}});
            let output = branches(&group, &source, "fixture")?;
            let carrier = output
                .iter()
                .find(|b| b.role == "source_owned_carrier")
                .ok_or_else(|| invalid("carrier metadata absent"))?;
            assert_eq!(
                carrier.predicate["target_encoding"],
                if scalar {
                    "scalar_integer"
                } else {
                    "integer_array_value"
                }
            );
            assert_eq!(
                carrier.predicate["transformation"],
                if scalar {
                    "insert_absent_or_preserve_equal_scalar_refuse_conflict"
                } else {
                    "append_or_reuse_exact_value_without_reindexing"
                }
            );
            assert_eq!(carrier.predicate.get("carrier_shape").is_some(), scalar);
        }
        Ok(())
    }
}

#[cfg(test)]
mod source_cardinality_metadata_tests {
    use super::*;
    #[test]
    fn scalar_and_array_roots_keep_their_own_order_and_empty_collection_policy() -> Result<(), Error>
    {
        for primary in [None, Some(false), Some(true)] {
            for additional in [false, true] {
                let mut value = json!({"id":"cardinality","source_field":"traffic","meaning":"Source root cardinality", "records":{"source_object":"network_traffic","target_collection":"event.ecspect.traffic_observation","event_reference":"ecspect.target.event.traffic_ref","event_binding":"primary","fields":[],"children":[],"companions":[]}});
                if let Some(array) = primary {
                    value["records"]["source_array"] = json!(array);
                }
                if additional {
                    value["roots"] = json!([{"source_field":"other","source_array":!primary.unwrap_or(true),"event_reference":"ecspect.target.event.other_ref","event_binding":"other"}]);
                }
                let group: SourceOwnedGroup = serde_json::from_value(value)?;
                let source = json!({"objects":{"network_traffic":{"attributes":{}}}});
                let output = branches(&group, &source, "fixture")?;
                assert_eq!(output.len(), if additional { 4 } else { 2 });
                for branch in output {
                    let array = if branch.field == "other" {
                        !primary.unwrap_or(true)
                    } else {
                        primary.unwrap_or(true)
                    };
                    let result = metadata(
                        &group,
                        &branch,
                        &json!({"type":"object_t","is_array":array}),
                    )?;
                    assert_eq!(
                        result["physical_order"],
                        if array {
                            "source_array_order"
                        } else {
                            "single_source_object"
                        }
                    );
                    assert_eq!(
                        result["empty_collection"],
                        if array {
                            json!("preserved")
                        } else {
                            Value::Null
                        }
                    );
                }
            }
        }
        Ok(())
    }
}
