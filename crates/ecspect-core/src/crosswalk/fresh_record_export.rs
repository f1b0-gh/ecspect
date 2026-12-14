//! Metadata for guarded fresh roots; linked ownership remains shared with other constructors.
mod attestation_export;
mod cis_benchmark_export;
mod config_state_device_export;
mod iam_privilege_crosswalk;
mod patch_state_device_os_export;
mod startup_item_crosswalk;
mod windows_service_name_export;
pub(crate) use iam_privilege_crosswalk::descriptions as iam_privilege_descriptions;
mod http_proxy_request_export;
mod http_response_export;
mod malware_export;
mod process_container_export;
mod process_container_image_export;
mod process_container_root_evidence_export;
use super::*;
use crate::conversion::finding_attack_graph_registry as finding_graph;
use crate::conversion::{
    AnchoredLinkedBoolean, AnchoredLinkedConstant, AnchoredLinkedDatePair,
    AnchoredLinkedEnumeration, AnchoredLinkedIdentity, AnchoredLinkedRecord, AnchoredRecordInteger,
    FreshRecordGroup, RecordTimestamp,
    fresh_records::proactive_scan as scan,
    fresh_records::reporting_metadata::{
        ROOT as METADATA_ROOT, SCHEMA as METADATA_SCHEMA, members as metadata_members,
    },
};
const ANALYSIS_ROLE: &str = "record_reported_finding_anomaly_analysis";
const GRAPH_ROLE: &str = "record_reported_finding_attack_graph";
const SMB_RPC_ROLE: &str = "record_reported_smb_dce_rpc";
const SENSOR_ROLE: &str = "record_reported_analytic_sensor";
use crate::conversion::{
    reported_tunnel_interface_ports as tunnel_ports,
    tunnel_interface_port_correspondences as tunnel_rows,
};
const TUNNEL_PORT_ROLE: &str = "record_tunnel_interface_ports";
use crate::conversion::{
    dhcp_relay_correspondences as relay_rows, reported_dhcp_relay_transaction as dhcp_relay,
};
const DHCP_RELAY_ROLE: &str = "reported_dhcp_relay";
const TUNNEL_INTERFACE_ROLE: &str = "reported_tunnel_interface";
const METADATA_ROOT_ROLE: &str = "record_reporting_metadata_root";
const METADATA_MEMBER_ROLE: &str = "record_reporting_metadata_member";
const SCAN_ROOT_ROLE: &str = "record_proactive_scan_root";
const SCAN_RAW_UID_ROLE: &str = "record_proactive_scan_raw_uid";
const REGISTRY_MARKER: &str = "registry_unnamed_value_marker";
const PROXY_ROOT_ROLE: &str = "record_reported_proxy_root";
const PROXY_ROOT_AUTHORITIES: [&str; 4] = [
    "ecspect.target.network_proxy.primary_ref",
    "related.ecspect.proxy.context",
    "related.ecspect.proxy.owned_next_ref",
    "related.ecspect.proxy.previous_ref",
];

pub(super) fn branches(group: &FreshRecordGroup) -> Result<Vec<RecordProjectionBranch>, Error> {
    if let Some(declaration) =
        crate::conversion::finding_anomaly_analysis_transaction::contract(group)?
    {
        return Ok(
            crate::conversion::finding_anomaly_analysis_correspondences::branches(declaration)?
                .into_iter()
                .map(|row| RecordProjectionBranch {
                    field: row.field,
                    target: row.target,
                    predicate: row.predicate,
                    role: ANALYSIS_ROLE,
                })
                .collect(),
        );
    }
    if let Some(graph) = finding_graph::contract(group)? {
        return finding_graph::fields(graph)?
            .map(|row| {
                let target = finding_graph::text(row, "target")?;
                let mut predicate = row.clone();
                if matches!(row["encoding"].as_str(), Some("object" | "ordered_objects")) {
                    predicate["scalar_object_owner_path"] = json!(target);
                }
                Ok(RecordProjectionBranch {
                    field: finding_graph::text(row, "source")?.into(),
                    target: target.into(),
                    role: GRAPH_ROLE,
                    predicate,
                })
            })
            .collect();
    }
    if let Some(owner) = group.reported_finding_product_source()? {
        let mut rows = vec![RecordProjectionBranch {
            field: format!("{owner}.product_uid"),
            target: "event.ecspect.collection_product.product_uid".into(),
            role: "record_reported_finding_product_uid",
            predicate: json!({"binding":"primary_finding_product_definition",
                "owner":"event.ecspect.finding_product_context.primary_product_ref",
                "backlink":"event.ecspect.collection_product.parent_ref",
                "parent_identity":"finding_info.uid_matches_entity.id",
                "format":"exact_string",
                "same_reported_uid":"preserve_one_value_with_both_source_paths",
                "different_reported_uid":"refused"}),
        }];
        if owner == "finding" {
            rows.push(RecordProjectionBranch {
                field: "finding.product".into(),
                target: "event.ecspect.collection_product".into(),
                role: "record_reported_finding_product_root",
                predicate: json!({"partial_object":true,
                    "binding":"primary_finding_product_definition",
                    "owner":"event.ecspect.finding_product_context.primary_product_ref",
                    "requires":"matching_primary_finding_uid",
                    "unconverted_members":"reported_by_occurrence_path"}),
            });
        }
        return Ok(rows);
    }
    if crate::conversion::reported_proxy_constructor::recognizes(group)? {
        return Ok(vec![RecordProjectionBranch {
            field: "proxy".into(),
            target: "related".into(),
            role: PROXY_ROOT_ROLE,
            predicate: json!({
                "source_encoding":"optional_scalar_recursive_proxy",
                "target_encoding":"ordered_occurrences",
                "root_reference":PROXY_ROOT_AUTHORITIES[0],
                "variant":"proxy_address",
                "source_child":"proxy_endpoint",
                "preserve_existing_occurrences":true,
                "same_value_merge":false,
            }),
        }]);
    }
    if let Some(declaration) = group.smb_dce_rpc()? {
        return Ok(
            crate::crosswalk::smb_dce_rpc_correspondences::branches(declaration)?
                .into_iter()
                .map(|branch| RecordProjectionBranch {
                    field: branch.field,
                    target: branch.target,
                    predicate: branch.predicate,
                    role: SMB_RPC_ROLE,
                })
                .collect(),
        );
    }
    if group.id == "reported_cis_benchmark_result" {
        return cis_benchmark_export::branches(group);
    }
    if let Some(declaration) = group.reported_analytic_sensor()? {
        return Ok(
            crate::crosswalk::analytic_sensor_correspondences::branches(declaration)?
                .into_iter()
                .map(|branch| RecordProjectionBranch {
                    field: branch.field,
                    target: branch.target,
                    predicate: branch.predicate,
                    role: SENSOR_ROLE,
                })
                .collect(),
        );
    }
    if let Some(declaration) = crate::conversion::startup_item_projection::declared(group)? {
        return startup_item_crosswalk::branches(declaration);
    }
    if group.id == "reported_iam_privilege_info" {
        return iam_privilege_crosswalk::branches(group);
    }
    if group.id == "reported_windows_service_names" {
        return windows_service_name_export::branches(group);
    }
    if let Some(declaration) = tunnel_ports::contract(group)? {
        return Ok(tunnel_rows::branches(declaration)?
            .into_iter()
            .map(|row| RecordProjectionBranch {
                field: row.field,
                target: row.target,
                predicate: row.predicate,
                role: TUNNEL_PORT_ROLE,
            })
            .collect());
    }
    let interface = match dhcp_relay::contract(group)? {
        Some(declaration) => Some((declaration, "record_dhcp_relay")),
        None => dhcp_relay::tunnel_contract(group)?
            .map(|declaration| (declaration, "record_tunnel_interface")),
    };
    if let Some((declaration, role)) = interface {
        return Ok(relay_rows::branches(declaration)?
            .into_iter()
            .map(|row| RecordProjectionBranch {
                role: if row.predicate["target_encoding"] == "raw_long" {
                    "record_fresh_identity"
                } else {
                    role
                },
                field: row.field,
                target: row.target,
                predicate: row.predicate,
            })
            .collect());
    }
    if crate::conversion::fresh_records::patch_state_device_os_registry::declaration(group)?
        .is_some()
    {
        return patch_state_device_os_export::branches(group);
    }
    if group.config_state_device()?.is_some() {
        return config_state_device_export::branches(group);
    }
    if let Some(roles) = group.http_response_roles()? {
        return Ok(http_response_export::branches(&roles));
    }
    if let Some(role) = group.reported_http_request()? {
        return Ok(http_proxy_request_export::branches(role));
    }
    if let Some(placement) = group.scan_placement()? {
        let owner = placement.owner();
        let root = if placement == scan::Placement::Remediation {
            json!({"source_encoding":"optional_singleton_object","target_encoding":"native_object_occurrence",
                "required_members":["type_id"],"identity_any_of":["name","uid"],
                "trigger_owner":scan::TRIGGER,"root_scope":{"field":format!("{owner}.{}",scan::ROLE_FIELD),"value":scan::REMEDIATION_ROLE},
                "native_reference":{"field":scan::NATIVE_REF,"binding":scan::REMEDIATION_BINDING,"target":owner},
                "existing_identity_or_trigger":"refused","absent_scan":"preserve_context",
                "preserve_other_owners":true})
        } else {
            json!({"source_encoding":"singleton_object","target_encoding":"native_scalar_object",
                    "required_members":["type_id"],"identity_any_of":["name","uid"],
                    "trigger_owner":scan::TRIGGER,"identity_layout":{"field":scan::LAYOUT,"value":"reported"},
                    "unclassified_source_class":{"field":scan::CLASSIFICATION,"value":"scan_activity"},
                    "existing_identity_or_trigger":"refused"})
        };
        let name = format!("{owner}.name");
        let uid = format!("{owner}.id");
        let numeric_uid = format!("{owner}.raw.uid_numeric");
        return Ok([
            (scan::ROOT, owner, SCAN_ROOT_ROLE, root),
            ("scan.name", name.as_str(), "record_proactive_scan_member", json!({"target_encoding":"keyword","transformation":"exact_copy"})),
            ("scan.uid", uid.as_str(), "record_proactive_scan_member", json!({"target_encoding":"keyword","transformation":"exact_copy"})),
            ("scan.uid_numeric", numeric_uid.as_str(), SCAN_RAW_UID_ROLE, json!({"target_encoding":"raw_long","requires_uid":true,"transformation":"exact_signed_integer"})),
            ("scan.type_id", scan::KIND, "record_proactive_scan_enum_known", json!({"in":[1,2,3,4,5,6,7],"values":scan::KNOWN,"target_encoding":"keyword"})),
            ("scan.type_id", scan::CODE, "record_proactive_scan_enum_unmapped", json!({"in":[0,99],"required_label_for":[99],"target_encoding":"long"})),
            ("scan.type", scan::LABEL, "record_proactive_scan_enum_label", json!({"paired_id":"scan.type_id","target_encoding":"keyword","transformation":"exact_copy"})),
        ].into_iter().map(|(field,target,role,predicate)| RecordProjectionBranch{
            field:field.into(),target:target.into(),role,predicate
        }).collect());
    }
    if let Some(roots) = group.joint_roots()? {
        let mut rows = Vec::new();
        for root in roots {
            rows.extend(branches(&single_root(group, root))?);
        }
        if group.joint_references() {
            let required: Vec<_> = roots.iter().map(|root| &root["source_path"]).collect();
            for row in &mut rows {
                if row.role == "record_fresh_reference" {
                    row.predicate["requires_all_source_roots"] = json!(required);
                }
            }
        }
        return Ok(rows);
    }
    let (sources, _) = group.paths()?;
    let [source] = sources.as_slice() else {
        return Err(invalid("one fresh source is required for this declaration"));
    };
    if let Some(owner) = group.osint_indicator_owner()? {
        return Ok(malware_export::osint_branches(
            source,
            &group.records["osint_malware"],
            owner,
        ));
    }
    if let Some(layout) = group.records.get("malware_observations") {
        return Ok(malware_export::branches(source, layout));
    }
    if let Some(layout) = group.records.get("attestation_evidence") {
        return attestation_export::branches(source, layout);
    }
    if group.is_reporting_metadata()? {
        let (_, targets) = group.paths()?;
        let owner = RecordProjectionBranch {
            field: METADATA_ROOT.into(),
            target: METADATA_SCHEMA.into(),
            role: METADATA_ROOT_ROLE,
            predicate: json!({"required_members":["version","product"],"product_identity_any_of":["name","uid"],
                "scope":"partial_native_projection","owners":targets}),
        };
        let members = metadata_members(group.original_syslog_facility()).map(|field| {
            let mut predicate = json!({
                "target_encoding": field.kind,
                "source_encoding": if field.kind == "long" { "signed_long" } else { "scalar_text" },
                "transformation": "exact_copy",
                "requires_uid": field.source == "product.uid_numeric",
            });
            if matches!(field.source, "log_facility" | "log_facility_id") {
                predicate["transformation"] =
                    json!("copy_original_standard_code_or_its_observed_matching_caption");
                predicate["original_syslog_facility"] = json!({
                    "inclusive_code_range": [0, 23],
                    "caption": "exact_ocsf_caption_when_present",
                    "source_other_code": 99,
                    "other_or_unqualified": "retained_in_original",
                    "source_owner": "original_metadata_only",
                });
            }
            RecordProjectionBranch {
                field: format!("{METADATA_ROOT}.{}", field.source),
                target: field.target.into(),
                role: METADATA_MEMBER_ROLE,
                predicate,
            }
        });
        return Ok(std::iter::once(owner).chain(members).collect());
    }
    let records = &group.records;
    let target = records["target_collection"]
        .as_str()
        .ok_or_else(|| invalid("fresh target missing"))?;
    let fields: Vec<RecordField> = serde_json::from_value(records["fields"].clone())?;
    let enums: Vec<AnchoredLinkedEnumeration> = serde_json::from_value(
        records
            .get("enumerations")
            .cloned()
            .unwrap_or_else(|| json!([])),
    )?;
    let linked: Vec<AnchoredLinkedRecord> =
        serde_json::from_value(records["linked_records"].clone())?;
    let scalar = records["target_shape"] == "scalar";
    let mut root_predicate = if scalar {
        json!({"source_encoding":"singleton_object","target_encoding":"native_scalar_object",
            "transformation":"construct_singleton_root","existing_target":"refused_when_source_present"})
    } else {
        json!({"source_encoding":"object_occurrences","target_encoding":"native_object_array","transformation":"append_one_root_per_source_occurrence","equal_values_and_uids":"never_merged"})
    };
    if records["require_source"] == true {
        root_predicate["source_required"] = json!(true);
    }
    if records["allow_flat_scalar_owner"] == true {
        root_predicate["native_owner_authority"] =
            json!("explicit_object_or_current_singleton_text_members");
    }
    if let Some(witness) = records.get("source_reference_witness") {
        root_predicate["source_reference_witness"] = witness.clone();
        root_predicate["source_reference_comparison"] =
            json!("exact_text_in_original_and_staged_context");
    }
    if records["source_presence"] == "validate_source" {
        root_predicate["source_presence"] = json!({
            "validation":"pinned_required_and_at_least_one_constraints",
            "unprojected_members":"report_source_paths"
        });
    }
    if let Some(selectors) = records.get("untagged_selectors").and_then(Value::as_array) {
        root_predicate["omitted_native_selectors"] = json!(selectors);
    }
    if fields.iter().any(|field| field.source == "uid") {
        root_predicate["optional_uid"] = json!("copied_only_if_present");
    }
    if let Some(reference) = records.get("root_reference_list").filter(|v| !v.is_null()) {
        root_predicate["root_reference_list"] = json!({
            "binding":reference["binding"],
            "forward_path":reference["field"],
            "order":"source_occurrence_order_after_preserved_context_prefix",
            "verification":"exact_native_links_before_publication",
        });
        if reference["select_alternative"] == true {
            root_predicate["root_reference_list"]["select_alternative"] = json!(true);
        }
        if let Some(inverse) = reference["inverse_field"].as_str() {
            root_predicate["root_reference_list"]["inverse_path"] =
                json!(format!("{target}.{inverse}"));
        }
    }
    let mut rows = vec![RecordProjectionBranch {
        field: source.to_owned(),
        target: target.into(),
        role: "record_fresh_root",
        predicate: root_predicate,
    }];
    if records["databucket_type"] == true {
        for (field, leaf, predicates) in [
            (
                "type_id",
                "sub_type",
                json!({"codes":[1,2,3], "value":"pinned_caption",
                "same_occurrence_reference":"ecspect.resource.type_kind_ref"}),
            ),
            (
                "type_id",
                "ecspect.resource.unmapped_type_code",
                json!({"codes":[0,99], "value":"original_integer"}),
            ),
            (
                "type",
                "sub_type",
                json!({"codes":[0,99], "value":"exact_reported_text",
                "same_occurrence_reference":"ecspect.resource.type_label_ref",
                "known_code_other_label":"reported_unconverted"}),
            ),
        ] {
            rows.push(RecordProjectionBranch {
                field: format!("{source}.{field}"),
                target: format!("{target}.{leaf}"),
                role: "record_fresh_databucket_type",
                predicate: predicates,
            });
        }
    }
    if records["databucket_addresses"] == true {
        for (field, leaf, reference) in [
            ("hostname", "hosts", "hostname_ref"),
            ("ip", "ip", "ip_ref"),
        ] {
            rows.push(RecordProjectionBranch {
                field: format!("{source}.{field}"),
                target: format!("related.{leaf}"),
                role: "record_fresh_databucket_address",
                predicate: json!({"source_encoding":"exact_scalar_text","target_encoding":"single_value_array",
                    "occurrence":"one_new_related_record_per_bucket_with_an_address",
                    "owner_reference":"entity.target.ecspect.resource.address_ref",
                    "leaf_reference":format!("entity.target.ecspect.resource.{reference}")}),
            });
        }
    }
    if let Some(rule) = records.get("inline_text_records") {
        let source_member = rule["source"]
            .as_str()
            .ok_or_else(|| invalid("inline record source missing"))?;
        let target_member = rule["target"]
            .as_str()
            .ok_or_else(|| invalid("inline record target missing"))?;
        let collection = format!("{target}.{target_member}");
        let children: Vec<RecordField> = serde_json::from_value(rule["fields"].clone())?;
        rows.push(RecordProjectionBranch {
            field: format!("{source}.{source_member}"),
            target: collection.clone(),
            role: "record_fresh_inline_array",
            predicate: json!({"encoding":"typed_inline_object_array","order":"source_order",
                "empty":"preserved","duplicates":"preserved","unknown_members":"reported_by_occurrence_path",
                "member_authorities":children.iter().map(|field| format!("{collection}.{}", field.target)).collect::<Vec<_>>()}),
        });
        rows.extend(children.into_iter().map(|field| RecordProjectionBranch {
            field: format!("{source}.{source_member}[].{}", field.source),
            target: format!("{collection}.{}", field.target),
            role: "record_fresh_inline_member",
            predicate: json!({"encoding":field.source_encoding,"owner":collection}),
        }));
    }
    if let Some(child) = records["nested_source_root"].as_str() {
        let nested_target = records["nested_source_target"].as_str();
        rows.push(RecordProjectionBranch {
            field: format!("{source}.{child}"),
            target: nested_target
                .map_or_else(|| target.to_owned(), |path| format!("{target}.{path}")),
            role: "record_fresh_nested_root",
            predicate: json!({
                "transformation": if nested_target.is_some() {
                    "project_optional_child_on_same_native_occurrence"
                } else {
                    "project_required_child_members_onto_same_native_owner"
                },
                "source_parent": source,
                "source_required": nested_target.is_none(),
                "source_encoding": "singleton_object",
                "unconverted_members": "reported_by_occurrence_path",
            }),
        });
    }
    if let Some(objects) = records["nested_objects"].as_object() {
        for (child, path) in objects {
            let path = path
                .as_str()
                .ok_or_else(|| invalid("fresh nested object target must be text"))?;
            let field = format!("{source}.{child}");
            let (parent, _) = field
                .rsplit_once('.')
                .ok_or_else(|| invalid("fresh nested object source has no parent"))?;
            rows.push(RecordProjectionBranch {
                field: field.clone(),
                target: format!("{target}.{path}"),
                role: "record_fresh_nested_root",
                predicate: json!({
                    "transformation":"project_optional_child_on_same_native_occurrence",
                    "source_parent":parent,"source_required":false,
                    "source_encoding":"singleton_object","empty_object":"preserved",
                    "unconverted_members":"reported_by_occurrence_path",
                }),
            });
        }
    }
    if records["project_parent_root"] == true {
        let (parent, _) = source
            .split_once('.')
            .ok_or_else(|| invalid("fresh parent root needs a required child path"))?;
        let mut predicate = rows[0].predicate.clone();
        predicate["source_encoding"] = json!("singleton_object");
        predicate["transformation"] = json!("project_required_child_on_behalf_of_parent");
        predicate["required_source_child"] = json!(source);
        predicate["parent_siblings"] = json!("reported_as_unconverted");
        rows.push(RecordProjectionBranch {
            field: parent.into(),
            target: target.into(),
            role: "record_fresh_enclosing_root",
            predicate,
        });
    }
    if let Some(layout) = records.get("identity_layout") {
        rows[0].predicate["identity_layout"] = layout.clone();
        let account_field = layout["account"]["discriminator"]
            .as_str()
            .ok_or_else(|| invalid("fresh account identity discriminator missing"))?;
        rows[0].predicate["account_layout_field"] = json!(format!("{target}.{account_field}"));
        rows[0].predicate["projection_scope"] = json!("reported_identity_members");
        rows.extend(group.identity_csv_placements(target)?.into_iter().map(
            |(member, target, predicate)| RecordProjectionBranch {
                field: format!("{source}.{member}"),
                target,
                role: "record_fresh_identity",
                predicate,
            },
        ));
    }
    let prepend = records
        .get("prepend_scalar_text")
        .map(|rule| {
            let legacy = rule["source"]
                .as_str()
                .ok_or_else(|| invalid("legacy text source missing"))?;
            let array = rule["target"]
                .as_str()
                .ok_or_else(|| invalid("legacy text array target missing"))?;
            Ok::<_, Error>((legacy, array))
        })
        .transpose()?;
    for field in fields {
        let singleton = records["singleton_text_arrays"]
            .as_array()
            .is_some_and(|values| {
                values
                    .iter()
                    .any(|v| v.as_str() == Some(field.target.as_str()))
            });
        let mut predicate = if let crate::conversion::ObjectTextSourceEncoding::JsonValue {
            max_bytes,
            object_only,
        } = field.source_encoding
        {
            json!({"source_encoding":if object_only {"json_object"} else {"json_value"},"target_encoding":"opaque_json_text",
                "transformation":"encode_opaque_exact_json_text","max_bytes":max_bytes,
                "null":if object_only {"refused"} else {"encoded_as_json_text"},"number_tokens":"preserved","literal_keys":"preserved",
                "payload_normalization":"not_certified","comparison":"exact_encoded_text"})
        } else {
            json!({"source_encoding":field.source_encoding,"target_encoding":if singleton {"singleton_text_array"} else if matches!(field.source_encoding,crate::conversion::ObjectTextSourceEncoding::TextArray) {"ordered_text_array"} else {"scalar_text"},"transformation":if singleton {"wrap_scalar_text_in_singleton_array"} else {"copy_typed_text"},"value_pointer_suffix":if singleton {"/0"} else {""}})
        };
        if let Some((legacy, array)) = prepend
            && field.target == array
        {
            predicate["index_offset"] =
                json!({"by":1,"when_source_present":format!("{source}.{legacy}")});
        }
        if records["email_address_roles"] == true && matches!(field.source.as_str(), "from" | "to")
        {
            predicate["source_lexical"] = json!("ocsf_email");
        }
        if records["literal_text_enums"]
            .as_array()
            .is_some_and(|names| {
                names
                    .iter()
                    .any(|name| name.as_str() == Some(field.source.as_str()))
            })
        {
            predicate["source_domain"] = json!("pinned_text_enum_literals");
            predicate["unknown_source_value"] = json!("atomic_refusal");
        }
        rows.push(RecordProjectionBranch {
            field: format!("{source}.{}", field.source),
            target: format!("{target}.{}", field.target),
            role: "record_fresh_member",
            predicate,
        });
    }
    if let Some((legacy, array)) = prepend {
        rows.push(RecordProjectionBranch {
            field: format!("{source}.{legacy}"),
            target: format!("{target}.{array}"),
            role: "record_fresh_member",
            predicate: json!({
                "source_encoding": "text",
                "target_encoding": "ordered_text_array",
                "transformation": "prepend_deprecated_scalar_text",
                "value_pointer_suffix": "/0",
                "coexisting_array": "preserve_order_and_duplicates"
            }),
        });
    }
    if records["compose_registry_value_path"] == true {
        for member in ["path", "name"] {
            rows.push(RecordProjectionBranch {
                field: format!("{source}.{member}"),
                target: format!("{target}.path"),
                role: "record_fresh_member",
                predicate: json!({
                    "transformation": "compose_registry_value_full_path",
                    "key_path_source": format!("{source}.path"),
                    "value_name_source": format!("{source}.name"),
                    "separator": "\\",
                    "key_ending_in_separator": "preserve_existing_separator",
                    "empty_name": "preserve_key_path_and_empty_registry_value",
                    "required_inputs": true
                }),
            });
        }
    }
    if records["registry_default_value_marker"] == true {
        rows.push(RecordProjectionBranch {
            field: format!("{source}.name"),
            target: "ecspect.target.registry.is_default_value".into(),
            role: "record_fresh_member",
            predicate: json!({"transformation":REGISTRY_MARKER,
                "source_condition":"empty_name", "target_value":true}),
        });
    }
    if let Some(ancestry) = records.get("ancestry").filter(|value| !value.is_null()) {
        use crate::conversion::process_ancestry_projection::{Ancestry, SOURCE};
        let ancestry: Ancestry = serde_json::from_value(ancestry.clone())?;
        let array_source = format!("{source}.{SOURCE}");
        let array_target = format!("{target}.{}", ancestry.target);
        rows.push(RecordProjectionBranch {
            field: array_source.clone(), target: array_target.clone(), role: "record_process_ancestry_root",
            predicate: json!({"source_order":"preserved", "duplicates":"preserved", "explicit_empty":"preserved",
                "transformation":"construct_one_typed_occurrence_per_source_item"}),
        });
        for field in ancestry.fields {
            let transformation = match field.source.as_str() {
                "pid" => "exact_signed_integer_decimal",
                "uid_numeric" | "created_time" => "exact_signed_long",
                _ => "preserve_reported_text",
            };
            rows.push(RecordProjectionBranch {
                field: format!("{array_source}[].{}", field.source), target: format!("{array_target}.{}", field.target),
                role: "record_process_ancestry_member",
                predicate: json!({"transformation":transformation,"association":"same_source_ordinal",
                    "source_record":"process_entity","target_parent":array_target}),
            });
        }
    }
    let booleans: Vec<AnchoredLinkedBoolean> = serde_json::from_value(
        records
            .get("booleans")
            .cloned()
            .unwrap_or_else(|| json!([])),
    )?;
    for field in booleans {
        rows.push(RecordProjectionBranch {
            field: format!("{source}.{}", field.source),
            target: format!("{target}.{}", field.target),
            role: "record_fresh_member",
            predicate: json!({"source_encoding":"boolean","target_encoding":"boolean",
                "transformation":"copy_boolean","values":[false,true]}),
        });
    }
    if let Some(environment) = records.get("environment").filter(|value| !value.is_null()) {
        let environment: crate::conversion::process_environment_projection::EnvironmentProjection =
            serde_json::from_value(environment.clone())?;
        let source_root = format!("{source}.{}", environment.source);
        for (field, part) in [
            (source_root.clone(), "collection"),
            (format!("{source_root}[].name"), "name"),
            (format!("{source_root}[].value"), "value"),
        ] {
            rows.push(RecordProjectionBranch {
                field, target: format!("{target}.{}", environment.values), role: "record_fresh_environment",
                predicate: json!({"part":part,"binding":environment.binding,
                    "separators":format!("{target}.{}",environment.separators),
                    "capture_field":format!("{target}.{}",environment.capture_field),"capture":environment.capture,
                    "source_order":"preserved","duplicates":"preserved","explicit_empty":"preserved",
                    "transformation":"join_name_and_value_with_separator_ordinal"}),
            });
        }
    }
    let integers: Vec<AnchoredRecordInteger> = serde_json::from_value(
        records
            .get("integers")
            .cloned()
            .unwrap_or_else(|| json!([])),
    )?;
    for mut row in anchored_integer_branches(&integers, source, target, false) {
        row.role = if row.role == "record_integer_numeric" {
            "record_fresh_integer_numeric"
        } else {
            "record_fresh_integer_decimal"
        };
        rows.push(row);
    }
    let timestamps: Vec<RecordTimestamp> = serde_json::from_value(
        records
            .get("timestamps")
            .cloned()
            .unwrap_or_else(|| json!([])),
    )?;
    for pair in &timestamps {
        for (index, (field, leaf)) in pair.sources().into_iter().zip(pair.targets()).enumerate() {
            rows.push(RecordProjectionBranch {
                field: format!("{source}.{field}"),
                target: format!("{target}.{leaf}"),
                role: "record_fresh_timestamp",
                predicate: owned_projection_metadata(
                    OwnedProjection::Timestamp(pair, index),
                    source,
                ),
            });
        }
    }
    let dates: Vec<AnchoredLinkedDatePair> = serde_json::from_value(
        records
            .get("date_pairs")
            .cloned()
            .unwrap_or_else(|| json!([])),
    )?;
    anchored_linked_export::date_pair_branches(
        &dates,
        source,
        target,
        "record_fresh_native_date_pair",
        &mut rows,
    );
    if let Some(value) = records.get("identity").filter(|v| !v.is_null()) {
        let identity: AnchoredLinkedIdentity = serde_json::from_value(value.clone())?;
        let mut identities = anchored_linked_export::identity_branches(&identity, source, target);
        for row in &mut identities {
            row.role = "record_fresh_identity";
            if let Some(object) = row.predicate.as_object_mut()
                && let Some(identity) = object.remove("linked_identity")
            {
                object.insert("root_identity".into(), identity);
            }
        }
        rows.extend(identities);
    }
    let constants: Vec<AnchoredLinkedConstant> = serde_json::from_value(
        records
            .get("presence_constants")
            .cloned()
            .unwrap_or_else(|| json!([])),
    )?;
    for constant in constants {
        rows.push(RecordProjectionBranch {
            field: format!("{source}.{}", constant.source),
            target: format!("{target}.{}", constant.target),
            role: "record_fresh_presence_constant",
            predicate: json!({"when":"source_member_present", "constant":constant.value,
                "source_encoding":"member_presence", "target_encoding":"native_constant",
                "transformation":"emit_authored_presence_discriminator"}),
        });
    }
    if let Some(reference) = records.get("root_reference").filter(|v| !v.is_null()) {
        let field = reference["field"]
            .as_str()
            .ok_or_else(|| invalid("fresh reference field missing"))?;
        let mut binding = json!({"kind":"root_reference", "name":reference["binding"], "source":field, "target":target});
        if reference["select_alternative"] == true {
            binding["select_alternative"] = json!(true);
        }
        rows.push(RecordProjectionBranch {
            field: source.to_owned(), target: field.into(), role: "record_fresh_reference",
            predicate: json!({"source_encoding":"singleton_object", "target_encoding":"canonical_object_pointer",
                "transformation":if scalar {"reference_newly_constructed_root"} else {"reference_newly_appended_root"},
                "existing_reference":"refused_when_source_present",
                "binding":binding}),
        });
    }
    if let Some(parent) = records
        .get("direct_parent")
        .filter(|value| !value.is_null())
    {
        let mut declaration = parent
            .as_object()
            .cloned()
            .ok_or_else(|| invalid("direct Process parent declaration must be an object"))?;
        let parent_target = format!("{target}.parent");
        declaration.extend([
            ("source_path".into(), json!(["process", "parent_process"])),
            ("source_object".into(), json!("process")),
            ("target_collection".into(), json!(parent_target)),
            ("target_shape".into(), json!("scalar")),
        ]);
        declaration
            .entry("linked_records")
            .or_insert_with(|| json!([]));
        if let Some(fingerprint) = records.get("container_fingerprint") {
            declaration.insert("container_fingerprint".into(), fingerprint.clone());
        }
        let child = single_root(group, &Value::Object(declaration));
        for mut branch in branches(&child)? {
            branch.predicate["source_role"] = json!("reported_direct_parent");
            branch.predicate["native_parent_owner"] = json!(parent_target);
            if branch.role == "record_fresh_root" {
                branch.role = "record_process_direct_parent";
                branch.predicate["scalar_object_owner_path"] = json!(parent_target);
            }
            rows.push(branch);
        }
    }
    process_container_export::append(records, source, target, &mut rows)?;
    let root_enum_start = rows.len();
    anchored_linked_export::enumeration_branches(&enums, source, target, &mut rows);
    for row in &mut rows[root_enum_start..] {
        row.role = match row.role {
            "record_linked_enum_known" => "record_fresh_enum_known",
            "record_linked_enum_unmapped" => "record_fresh_enum_unmapped",
            _ => "record_fresh_enum_label",
        };
    }
    if let Some(children) = records.get("inline_children") {
        let children: Vec<crate::conversion::AnchoredChildCollection> =
            serde_json::from_value(children.clone())?;
        anchored_child_export::branches(&children, source, target, &[], false, &mut rows);
    }
    anchored_linked_export::branches(
        &linked,
        (
            records["source_object"]
                .as_str()
                .ok_or_else(|| invalid("fresh source object missing"))?,
            source,
        ),
        target,
        &[],
        &mut rows,
    );
    for row in &mut rows {
        row.predicate["target_occurrence"] =
            json!(if row.predicate["transformation"] == REGISTRY_MARKER {
                "singleton_registry_metadata"
            } else if row.role == "record_fresh_reference" {
                "new_root_pointer"
            } else {
                "always_append_under_new_source_root"
            });
        if let Some(scope) = records.get("scope").filter(|v| !v.is_null()) {
            let (field, value): (String, String) = serde_json::from_value(scope.clone())?;
            row.predicate["root_scope"] =
                json!({"field":format!("{target}.{field}"),"value":value});
        }
    }
    if group.id == "reported_network_file_actor" {
        if ["uid", "name"].into_iter().all(|member| {
            rows.iter().any(|row| {
                row.field == format!("actor.idp.{member}")
                    && row.target == format!("{target}.reported_idp.{member}")
            })
        }) {
            rows.push(RecordProjectionBranch {
                field: "actor.idp".into(),
                target: format!("{target}.reported_idp"),
                role: "record_fresh_nested_root",
                predicate: json!({
                    "transformation":"project_optional_child_on_same_native_occurrence",
                    "source_parent":"actor","source_required":false,
                    "source_encoding":"singleton_object","partial_object":true,
                    "required_witnesses":[["uid"],["name"]],
                    "unconverted_members":"reported_by_occurrence_path",
                }),
            });
        }
        if ["algorithm_id", "value"].into_iter().all(|member| {
            rows.iter().any(|row| {
                row.field == format!("actor.idp.fingerprint.{member}")
                    && row.target == format!("{target}.reported_idp.fingerprint.{member}")
            })
        }) {
            rows.push(RecordProjectionBranch {
                field: "actor.idp.fingerprint".into(),
                target: format!("{target}.reported_idp.fingerprint"),
                role: "record_fresh_nested_root",
                predicate: json!({
                    "transformation":"project_optional_child_on_same_native_occurrence",
                    "source_parent":"actor.idp","source_required":false,
                    "source_encoding":"singleton_object","required_members":["algorithm_id","value"],
                    "partial_object":false,
                }),
            });
        }
        if ["issuer", "serial_number"].into_iter().all(|member| {
            rows.iter().any(|row| {
                row.field == format!("actor.idp.sso.certificate.{member}")
                    && row.target == format!("{target}.reported_idp.sso.certificate.{member}")
            })
        }) {
            rows.push(RecordProjectionBranch {
                field: "actor.idp.sso.certificate".into(),
                target: format!("{target}.reported_idp.sso.certificate"),
                role: "record_fresh_nested_root",
                predicate: json!({
                    "transformation":"project_optional_child_on_same_native_occurrence",
                    "source_parent":"actor.idp.sso","source_required":false,
                    "source_encoding":"singleton_object","required_members":["issuer","serial_number"],
                }),
            });
        }
        let alternatives = [
            ("process", "actor.process.pid"),
            ("user", "actor.user.uid"),
            ("iam_role", "actor.iam_role.uid"),
            ("invoked_by", "actor.invoked_by"),
            ("session", "actor.session.uid"),
            ("application", "actor.application.uid"),
            ("app_name", "actor.app_name"),
            ("app_uid", "actor.app_uid"),
        ];
        if alternatives
            .iter()
            .all(|(_, field)| rows.iter().any(|row| row.field == *field))
        {
            for row in rows
                .iter_mut()
                .filter(|row| row.role == "record_fresh_root")
            {
                row.predicate["partial_object"] = json!(true);
                row.predicate["reported_alternatives"] =
                    json!(alternatives.map(|(branch, _)| branch));
                row.predicate["unprojected_members"] = json!("reported_by_source_occurrence");
            }
        } else {
            rows.retain(|row| row.role != "record_fresh_root");
        }
    }
    Ok(rows)
}
fn single_root(group: &FreshRecordGroup, root: &Value) -> FreshRecordGroup {
    FreshRecordGroup {
        id: group.id.clone(),
        meaning: group.meaning.clone(),
        records: root.clone(),
    }
}

pub(super) fn metadata(
    group: &FreshRecordGroup,
    branch: &RecordProjectionBranch,
    attribute: &Value,
    reference: &Value,
) -> Result<Value, Error> {
    if branch.role == SMB_RPC_ROLE {
        return Ok(json!({
            "operation":"reported_smb_dce_rpc","group_id":group.id,"meaning":group.meaning,
            "role":branch.role,"predicate":branch.predicate,"atomic":true,
            "source_requirement":attribute["requirement"],"source_array":attribute["is_array"] == true,
            "existing_target":"exact_record_replay_only","hash_preconditions":"original_source_and_context_bytes",
            "reserved_source_class":{"path":"event.ecspect.source_schema.classification.schema_class","value":"smb_activity"},
        }));
    }
    if branch.role == cis_benchmark_export::ROLE {
        return Ok(cis_benchmark_export::metadata(group, branch, attribute));
    }
    if branch.role == SENSOR_ROLE {
        let declaration = group
            .reported_analytic_sensor()?
            .ok_or_else(|| invalid("Missing analytic sensor declaration"))?;
        return Ok(json!({
            "operation":"reported_analytic_sensor", "group_id":group.id, "meaning":group.meaning,
            "role":branch.role, "predicate":branch.predicate, "atomic":true,
            "owner":declaration["owner"], "native_binding":declaration["reported"]["binding"],
            "source_requirement":attribute["requirement"], "source_array":attribute["is_array"] == true,
            "hash_preconditions":"original_source_and_context_bytes",
        }));
    }
    if branch.role == startup_item_crosswalk::ROLE {
        return Ok(startup_item_crosswalk::metadata(group, branch, attribute));
    }
    if branch.role == iam_privilege_crosswalk::ROLE {
        return Ok(iam_privilege_crosswalk::metadata(group, branch, attribute));
    }
    if branch.role == windows_service_name_export::ROLE {
        return Ok(windows_service_name_export::metadata(
            group, branch, attribute,
        ));
    }
    if branch.role == TUNNEL_PORT_ROLE {
        let declaration = tunnel_ports::contract(group)?
            .ok_or_else(|| invalid("Missing Tunnel port declaration"))?;
        return Ok(json!({
            "operation":"reported_tunnel_interface_ports","group_id":group.id,"meaning":group.meaning,
            "role":branch.role,"predicate":branch.predicate,"atomic":true,
            "source_requirement":attribute["requirement"],"identity":"same_explicit_owner_with_matching_source_witnesses",
            "target_owner":declaration["target_owner"],
            "existing_target":"exact_list_replay_only","hash_preconditions":"original_source_and_context_bytes",
        }));
    }
    if let Some(role) = typed_interface_role(branch) {
        let declaration = if role == DHCP_RELAY_ROLE {
            dhcp_relay::contract(group)?
        } else {
            dhcp_relay::tunnel_contract(group)?
        }
        .ok_or_else(|| invalid("Missing typed Network Interface declaration"))?;
        return Ok(json!({
            "operation":role,"group_id":group.id,"meaning":group.meaning,
            "role":branch.role,"predicate":branch.predicate,"atomic":true,
            "source_requirement":attribute["requirement"],"target_owner":declaration["target_owner"],
            "address_occurrences":"new_positions_in_retained_related_pool",
            "hash_preconditions":"original_source_and_context_bytes",
        }));
    }
    if branch.role == patch_state_device_os_export::ROLE {
        return Ok(patch_state_device_os_export::metadata(
            group, branch, attribute,
        ));
    }
    if group.config_state_device()?.is_some() {
        return config_state_device_export::metadata(group, branch, attribute, reference);
    }
    if branch.role == ANALYSIS_ROLE {
        let contract = crate::conversion::finding_anomaly_analysis_transaction::contract(group)?
            .ok_or_else(|| invalid("Missing Finding analysis contract"))?;
        return Ok(json!({
            "operation":"reported_finding_anomaly_analysis","group_id":group.id,"meaning":group.meaning,
            "role":branch.role,"predicate":branch.predicate,"atomic":true,
            "source_requirement":attribute["requirement"],"owner":contract["ownership"],
            "existing_analyses":"retained_as_ordered_prefix",
            "hash_preconditions":"original_source_and_context_bytes",
        }));
    }
    if branch.role == GRAPH_ROLE {
        let graph =
            finding_graph::contract(group)?.ok_or_else(|| invalid("Missing graph declaration"))?;
        return Ok(json!({
            "operation":"reported_finding_attack_graph","group_id":group.id,"meaning":group.meaning,
            "role":branch.role,"predicate":branch.predicate,"atomic":true,
            "source_requirement":attribute["requirement"],"owner":graph["owner"],
            "endpoints":graph["endpoints"],"hash_preconditions":"original_source_and_context_bytes",
        }));
    }
    if matches!(
        branch.role,
        "record_reported_finding_product_uid" | "record_reported_finding_product_root"
    ) {
        return Ok(json!({
            "operation":"reported_finding_product","group_id":group.id,"meaning":group.meaning,
            "role":branch.role,"predicate":branch.predicate,"atomic":true,
            "source_requirement":attribute["requirement"],
            "hash_preconditions":"original_source_and_context_bytes",
            "whole_product_coverage":"incomplete",
        }));
    }
    if branch.role == PROXY_ROOT_ROLE {
        return Ok(json!({
            "operation":"reported_network_proxy","group_id":group.id,"meaning":group.meaning,
            "role":branch.role,"predicate":branch.predicate,"atomic":true,
            "source_requirement":attribute["requirement"],
            "hash_preconditions":"original_source_and_context_bytes",
            "existing_primary_reference":"refused_when_source_present",
            "absent_source":"preserve_original_context",
        }));
    }
    if branch.role.starts_with("record_http_response_") {
        return Ok(http_response_export::metadata(group, branch, attribute));
    }
    if branch.role.starts_with("record_proxy_http_request_") {
        let role = group
            .reported_http_request()?
            .ok_or_else(|| invalid("missing request export placement"))?;
        return Ok(http_proxy_request_export::metadata(
            group, branch, attribute, role,
        ));
    }
    if let Some(roots) = group.joint_roots()? {
        for root in roots {
            let path: Vec<String> = serde_json::from_value(root["source_path"].clone())?;
            let source = path.join(".");
            if branch.field == source
                || branch
                    .field
                    .strip_prefix(&source)
                    .is_some_and(|tail| tail.starts_with('.'))
            {
                let mut result = metadata(&single_root(group, root), branch, attribute, reference)?;
                if group.joint_references() {
                    if let Some(preconditions) = result["fresh_preconditions"].as_object_mut() {
                        preconditions.remove("deferred_required_reference");
                        preconditions.insert(
                            "original_context_validation".into(),
                            json!("all_diagnostics_except_missing_required_fresh_root"),
                        );
                    }
                    result["missing_target"] =
                        json!("append_root_and_link_only_when_all_roots_reported");
                    result["existing_reference"] = json!("refused_when_all_roots_reported");
                    result["joint_references"] = json!({
                        "source_roots":roots.iter().map(|root| &root["source_path"]).collect::<Vec<_>>(),
                        "write":"only_when_all_roots_were_constructed",
                        "validation":"complete_candidate",
                    });
                }
                return Ok(result);
            }
        }
        return Err(invalid("fresh CSV branch escaped its owning root"));
    }
    if let Some(owner) = group.osint_indicator_owner()? {
        return Ok(malware_export::osint_metadata(
            group,
            branch,
            attribute,
            &group.records["osint_malware"],
            owner,
        ));
    }
    if group.records.get("malware_observations").is_some() {
        return Ok(malware_export::metadata(group, branch, attribute));
    }
    if group.records.get("attestation_evidence").is_some() {
        return Ok(attestation_export::metadata(group, branch, attribute));
    }
    if group.is_reporting_metadata()? {
        return Ok(
            json!({"operation":"reporting_metadata","group_id":group.id,"meaning":group.meaning,
            "role":branch.role,"predicate":branch.predicate,"source_form":"scalar","source_requirement":attribute["requirement"],
            "atomic":true,"unconverted_members":"reported_by_source_pointer",
            "existing_product":"exact_same_value_or_matching_independent_product_uid_for_additions",
            "hash_preconditions":"original_source_and_context_bytes"}),
        );
    }
    if group.scan_placement()?.is_some() {
        let mut metadata = json!({"operation":"proactive_scan","group_id":group.id,"meaning":group.meaning,
            "role":branch.role,"predicate":branch.predicate,"source_form":"scalar","source_requirement":attribute["requirement"],
            "atomic":true,"unconverted_members":"reported_by_source_pointer",
            "hash_preconditions":"original_source_and_context_bytes"});
        if branch.role.starts_with("record_proactive_scan_enum_") {
            metadata["source_enum"] =
                reference["objects"][scan::ROOT]["attributes"]["type_id"]["enum"].clone();
        }
        return Ok(metadata);
    }
    let mut out = json!({"operation":"fresh_records","group_id":group.id,"meaning":group.meaning,"role":branch.role,"predicate":branch.predicate,
        "source_form":if attribute["is_array"]==true {"array"} else {"scalar"},
        "source_requirement":attribute["requirement"],"atomic":true,
        "source_validation":"owner_presence_and_mapped_member_domains","unconverted_members":"reported_by_occurrence_path"});
    out["source_form_deprecated"] = attribute.get("@deprecated").cloned().unwrap_or(Value::Null);
    if branch.role == "record_fresh_root"
        && branch.predicate["source_required"] == true
        && attribute["is_array"] == true
    {
        out["predicate"]["source_encoding"] = json!("object_array");
        out["predicate"]["empty_collection"] = json!("materialize_empty_when_target_absent");
    }
    if branch.role.starts_with("record_fresh_integer_") {
        out["source_caption"] = attribute["caption"].clone();
    }
    let linked = branch.predicate.get("linked_ancestry").is_some();
    if linked {
        anchored_linked_export::metadata(branch, reference, &mut out)?;
    } else if branch.predicate.get("child_ancestry").is_some() {
        let owner = group.records["source_object"]
            .as_str()
            .ok_or_else(|| invalid("fresh source object missing"))?;
        anchored_child_export::metadata_from_parent(
            owner,
            "child_ancestry",
            branch,
            reference,
            &mut out,
        )?;
        if branch.role.starts_with("record_linked_enum_") {
            let code = branch.predicate["paired_id"]
                .as_str()
                .unwrap_or(&branch.field);
            let owner = out["child_ancestry"]
                .as_array()
                .and_then(|chain| chain.last())
                .and_then(|step| step["source_record"].as_str())
                .ok_or_else(|| invalid("fresh child enum source owner missing"))?;
            let field = code
                .rsplit('.')
                .next()
                .ok_or_else(|| invalid("fresh child enum code missing"))?;
            out["source_enum"] = reference["objects"][owner]["attributes"][field]
                .get("enum")
                .filter(|value| value.is_object())
                .ok_or_else(|| invalid("fresh child enum vocabulary missing"))?
                .clone();
        }
    }
    if branch.role.starts_with("record_fresh_enum_") {
        let (sources, _) = group.paths()?;
        let [root] = sources.as_slice() else {
            return Err(invalid("fresh enum requires one source root"));
        };
        let code = branch.predicate["paired_id"]
            .as_str()
            .unwrap_or(&branch.field);
        let member = code
            .strip_prefix(root)
            .and_then(|tail| tail.strip_prefix('.'))
            .ok_or_else(|| invalid("fresh enum source is outside its root"))?;
        let owner = group.records["source_object"]
            .as_str()
            .ok_or_else(|| invalid("fresh source object missing"))?;
        let ancestry = anchored_child_export::scalar_owners(reference, owner, root, member)?;
        let owner = ancestry
            .last()
            .and_then(|entry| entry["object"].as_str())
            .unwrap_or(owner);
        let id = member
            .rsplit('.')
            .next()
            .ok_or_else(|| invalid("fresh enum source missing"))?;
        let vocabulary = &reference["objects"][owner]["attributes"][id]["enum"];
        if !ancestry.is_empty() {
            if !vocabulary.is_object() {
                return Err(invalid("nested fresh enum source vocabulary missing"));
            }
            out["source_enum_ancestry"] = json!(ancestry);
        }
        out["source_enum"] = vocabulary.clone();
    }
    out["existing_target"] = json!("preserved_without_matching_or_reuse");
    out["fresh_preconditions"] = json!({"source_sha256":"caller_supplied_original_bytes","context_sha256":"caller_supplied_original_bytes","changed_context_with_old_hash":"refused","original_context_validation":"all_diagnostics_except_missing_required_fresh_root","retry_original_inputs":"deterministic","publication_idempotency":"not_established","authentication":"not_established"});
    let explicit_root = !linked;
    if explicit_root {
        if let Some(selectors) = group
            .records
            .get("untagged_selectors")
            .and_then(Value::as_array)
        {
            out["omitted_native_selectors"] = json!(selectors);
        }
        if let Some(reference) = group
            .records
            .get("root_reference_list")
            .filter(|v| !v.is_null())
        {
            out["root_reference_list"] = reference.clone();
            out["existing_reference"] = json!("preserved_as_ordered_prefix");
            out["missing_target"] = json!("append_new_root_and_reference_list");
        } else if let Some(reference) = group.records.get("root_reference").filter(|v| !v.is_null())
        {
            out["root_reference"] = reference.clone();
            out["fresh_preconditions"]["original_context_validation"] =
                json!("all_diagnostics_except_missing_required_fresh_root_or_owned_reference");
            out["fresh_preconditions"]["deferred_required_reference"] = reference["field"].clone();
            out["existing_reference"] = json!("refused_when_source_present");
            out["missing_target"] = json!("append_new_root_and_reference");
        } else {
            out["missing_target"] = json!("append_new_root");
        }
        out["source_absent_existing_target"] = if group.records["require_source"] == true {
            json!("refused")
        } else {
            json!("preserved")
        };
        if group.records["target_shape"] == "scalar" {
            out["missing_target"] = if group
                .records
                .get("root_reference")
                .is_some_and(|reference| !reference.is_null())
            {
                json!("construct_singleton_root_and_reference")
            } else {
                json!("construct_singleton_root")
            };
            out["fresh_root"]["existing_scalar"] = json!("refused_when_source_present");
        } else {
            out["fresh_root"]["existing_scalar_pool"] =
                json!("wrap_object_when_appending_and_native_relations_remain_valid");
        }
    } else {
        out["linked_record"]["replay"] = json!("no_original_occurrence_reuse_under_fresh_roots");
        out["linked_record"]["shared_original_target"] = json!("not_applicable_fresh_roots");
        let inline = out["linked_ancestry"]
            .as_array()
            .and_then(|chain| chain.last())
            .is_some_and(|step| step["binding"]["kind"] == "inline_reference");
        out["missing_target"] = json!(if inline {
            "append_new_record_and_inline_reference"
        } else {
            "append_new_record_and_link"
        });
        out["source_absent_existing_target"] = json!("not_applicable_no_original_occurrence_reuse");
        out["linked_record"]["existing_scalar_pool"] =
            json!("wrap_object_when_appending_and_native_relations_remain_valid");
    }
    out["context_relocations"] = json!({"report":"original_context_pointer_to_first_array_element", "reference_rewriting":"none", "invalidated_native_relation":"atomic_refusal"});
    out["record_limit_scope"] = json!("entire_constructed_record_tree");
    if branch.predicate["transformation"] == REGISTRY_MARKER {
        out["existing_target"] = json!("preserve_boolean_matching_name_or_refuse");
        out["missing_target"] = json!("insert_true_only_for_explicitly_empty_name");
    }
    Ok(out)
}

// Role and tuple layout fields are written even when they have no source-value row.
// Preserve their native authorities alongside the explicitly projected members.
pub(super) fn target_authority(
    branch: &RecordProjectionBranch,
    branches: &[RecordProjectionBranch],
    authorities: &std::collections::BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
    context: &mut Value,
) -> Result<(String, Vec<String>), Error> {
    if branch.role.starts_with("record_http_response_") {
        return http_response_export::authority(
            branch,
            branches,
            authorities,
            ecs,
            inputs,
            context,
        );
    }
    if branch.role.starts_with("record_proxy_http_request_") {
        return http_proxy_request_export::authority(
            branch,
            branches,
            authorities,
            ecs,
            inputs,
            context,
        );
    }
    if branch.role.starts_with("record_malware_") {
        return malware_export::authority(branch, authorities, ecs, inputs, context);
    }
    if branch.role.starts_with("record_attestation_") {
        return attestation_export::authority(branch, branches, authorities, ecs, inputs, context);
    }
    let describe = |path: &str| -> Result<Value, Error> {
        let (kind, definitions) = record_field_authority(path, authorities, ecs, inputs)?;
        Ok(
            json!({"path":path,"type":kind,"nickel_definitions":definitions,
            "ecs_reference":ecs.field_provenance(path, inputs)?}),
        )
    };
    if branch.role == ANALYSIS_ROLE {
        let path = "event.ecspect.anomaly_analysis.finding_ref";
        context["finding_reference_authority"] = describe(path)?;
        let mut definitions: BTreeSet<_> = record_field_authority(path, authorities, ecs, inputs)?
            .1
            .into_iter()
            .collect();
        let (kind, fields, _) =
            anchored_linked_export::member_authority(branch, authorities, ecs, inputs)?;
        definitions.extend(fields);
        return Ok((kind, definitions.into_iter().collect()));
    }
    if branch.role == patch_state_device_os_export::ROLE {
        use crate::conversion::fresh_records::patch_state_device_os_registry::{
            EVENT_LINK, OBSERVATION, SOURCE_OS,
        };
        let mut definitions: BTreeSet<_> =
            record_field_authority(EVENT_LINK, authorities, ecs, inputs)?
                .1
                .into_iter()
                .collect();
        context["device_reference_authority"] = describe(EVENT_LINK)?;
        let marker = format!("{OBSERVATION}.source_context");
        definitions.extend(record_field_authority(&marker, authorities, ecs, inputs)?.1);
        context["device_marker_authority"] = describe(&marker)?;
        let kind = if branch.field == SOURCE_OS {
            let name = format!("{OBSERVATION}.os.name_ref");
            definitions.extend(record_field_authority(&name, authorities, ecs, inputs)?.1);
            context["device_os_member_authority"] = describe(&name)?;
            "object".into()
        } else {
            let (kind, fields) = record_field_authority(&branch.target, authorities, ecs, inputs)?;
            definitions.extend(fields);
            kind
        };
        return Ok((kind, definitions.into_iter().collect()));
    }
    if branch.role == config_state_device_export::ROOT_ROLE {
        let link = branch.predicate["owner_reference"]
            .as_str()
            .ok_or_else(|| invalid("Device root reference authority missing"))?;
        let scope = format!("{}.native_scope", branch.target);
        let mut definitions = BTreeSet::new();
        let mut members = Vec::new();
        for path in [link, scope.as_str()] {
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
            members.push(describe(path)?);
        }
        context["member_authorities"] = Value::Array(members);
        return Ok(("object".into(), definitions.into_iter().collect()));
    }
    if branch.role == "record_reported_finding_product_root" {
        let mut definitions = BTreeSet::new();
        let mut members = Vec::new();
        for path in [
            "event.ecspect.collection_product.binding",
            "event.ecspect.collection_product.product_uid",
            "event.ecspect.collection_product.parent_ref",
            "event.ecspect.finding_product_context.primary_product_ref",
        ] {
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
            members.push(describe(path)?);
        }
        context["member_authorities"] = Value::Array(members);
        return Ok(("object".into(), definitions.into_iter().collect()));
    }
    if branch.role == "record_fresh_inline_array" {
        let fields = branch.predicate["member_authorities"]
            .as_array()
            .ok_or_else(|| invalid("inline record member authority missing"))?;
        let mut definitions = BTreeSet::new();
        let mut members = Vec::new();
        for field in fields {
            let path = field
                .as_str()
                .ok_or_else(|| invalid("inline record member path missing"))?;
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
            members.push(describe(path)?);
        }
        context["member_authorities"] = Value::Array(members);
        return Ok(("object".into(), definitions.into_iter().collect()));
    }
    if branch.role == "record_fresh_nested_root" {
        let prefix = format!("{}.", branch.field);
        let owner_prefix = format!("{}.", branch.target);
        let mut definitions = BTreeSet::new();
        let mut members = Vec::new();
        for member in branches.iter().filter(|member| {
            member.field.starts_with(&prefix) && member.role != "record_fresh_nested_root"
        }) {
            if !member.target.starts_with(&owner_prefix) {
                return Err(invalid(
                    "fresh nested members must retain their native owner",
                ));
            }
            let mut authority = if anchored_child_export::is_collection(member.role)
                || member.predicate.get("scalar_object_owner_path").is_some()
            {
                let (kind, modules, _) =
                    anchored_linked_export::member_authority(member, authorities, ecs, inputs)?;
                definitions.extend(modules.iter().cloned());
                json!({"path":member.target,"type":kind,"nickel_definitions":modules})
            } else {
                definitions
                    .extend(record_field_authority(&member.target, authorities, ecs, inputs)?.1);
                describe(&member.target)?
            };
            authority["source_member"] = json!(member.field);
            members.push(authority);
        }
        if members.is_empty() {
            return Err(invalid(
                "fresh nested source root has no qualified projected members",
            ));
        }
        context["member_authorities"] = Value::Array(members);
        return Ok(("object".into(), definitions.into_iter().collect()));
    }
    if branch.role == PROXY_ROOT_ROLE {
        let mut definitions = BTreeSet::new();
        let mut fields = Vec::new();
        for path in PROXY_ROOT_AUTHORITIES {
            let authority = describe(path)?;
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
            fields.push(authority);
        }
        context["member_authorities"] = Value::Array(fields);
        return Ok(("object".into(), definitions.into_iter().collect()));
    }
    if branch.role == SMB_RPC_ROLE {
        if branch.predicate["encoding"] != "native_scalar_object" {
            return record_field_authority(&branch.target, authorities, ecs, inputs);
        }
        let prefix = format!("{}.", branch.target);
        let expected = if branch.target.ends_with(".interface") {
            6
        } else {
            11
        };
        let mut definitions = BTreeSet::new();
        let mut members = Vec::new();
        for member in branches.iter().filter(|row| {
            row.role == SMB_RPC_ROLE
                && row.target.starts_with(&prefix)
                && row.predicate["encoding"] != "native_scalar_object"
        }) {
            definitions.extend(record_field_authority(&member.target, authorities, ecs, inputs)?.1);
            members.push(describe(&member.target)?);
        }
        if members.len() != expected {
            return Err(invalid("Unexpected SMB DCE/RPC member authorities"));
        }
        context["member_authorities"] = Value::Array(members);
        return Ok(("object".into(), definitions.into_iter().collect()));
    }
    if branch.role == cis_benchmark_export::ROLE {
        return cis_benchmark_export::authority(branch, authorities, ecs, inputs, context);
    }
    if branch.role == SENSOR_ROLE {
        let mut definitions = BTreeSet::new();
        let mut links = Vec::new();
        for path in [
            "rule.ecspect.analytic.sensor_refs",
            "ecspect.target.analytic_sensor.analytic_ref",
            "ecspect.target.analytic_sensor.native_binding",
        ] {
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
            links.push(describe(path)?);
        }
        context["analytic_sensor_link_authorities"] = Value::Array(links);
        let (kind, fields) = record_field_authority(&branch.target, authorities, ecs, inputs)?;
        definitions.extend(fields);
        return Ok((kind, definitions.into_iter().collect()));
    }
    if matches!(
        branch.role,
        process_container_export::ROLE | process_container_image_export::ROLE
    ) {
        let mut definitions = BTreeSet::new();
        let (kind, target_definitions) =
            record_field_authority(&branch.target, authorities, ecs, inputs)?;
        definitions.extend(target_definitions);
        for key in [
            "owner_reference",
            "observation_reference",
            "member_reference",
        ] {
            if let Some(path) = branch.predicate[key]["path"].as_str() {
                let proof = describe(path)?;
                definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
                context["container_reference_authorities"][key] = proof;
            }
        }
        if branch.predicate["member_reference"]
            .get("required_file_role")
            .is_some()
        {
            let path = "file.ecspect.context.role";
            context["file_role_authority"] = describe(path)?;
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
        }
        let member = &branch.predicate["member_reference"];
        if member.get("dictionary").is_some() {
            let path = member["target"]
                .as_str()
                .ok_or_else(|| invalid("Image tag dictionary target missing"))?;
            context["dictionary_target_authority"] = describe(path)?;
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
        }
        if let Some(path) = branch.predicate["target_selection"]["field"].as_str() {
            context["container_reference_authorities"]["condition"] = describe(path)?;
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
        }
        return Ok((kind, definitions.into_iter().collect()));
    }
    if branch.role == startup_item_crosswalk::ROLE {
        return startup_item_crosswalk::authority(branch, authorities, ecs, inputs, context);
    }
    if branch.role == iam_privilege_crosswalk::ROLE {
        return iam_privilege_crosswalk::authority(branch, authorities, ecs, inputs, context);
    }
    if branch.role == windows_service_name_export::ROLE {
        return windows_service_name_export::authority(branch, authorities, ecs, inputs, context);
    }
    if branch.role == TUNNEL_PORT_ROLE {
        let mut definitions = BTreeSet::new();
        if branch.predicate["owner"] == "typed_reference" {
            let path = "event.ecspect.tunnel.interface_ref";
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
            context["tunnel_interface_reference_authority"] = describe(path)?;
        }
        let kind = if branch.predicate["encoding"] == "ordered_object_array" {
            let prefix = format!("{}.", branch.target);
            let mut members = Vec::new();
            for member in branches
                .iter()
                .filter(|row| row.role == TUNNEL_PORT_ROLE && row.target.starts_with(&prefix))
            {
                definitions
                    .extend(record_field_authority(&member.target, authorities, ecs, inputs)?.1);
                members.push(describe(&member.target)?);
            }
            if members.len() != 4 {
                return Err(invalid("Expected four native Tunnel port members"));
            }
            context["member_authorities"] = Value::Array(members);
            "object".into()
        } else {
            let (kind, files) = record_field_authority(&branch.target, authorities, ecs, inputs)?;
            definitions.extend(files);
            kind
        };
        return Ok((kind, definitions.into_iter().collect()));
    }
    if let Some(role) = typed_interface_role(branch) {
        let (path, authority) = if role == DHCP_RELAY_ROLE {
            ("event.ecspect.dhcp.relay_ref", "relay_reference_authority")
        } else {
            (
                "event.ecspect.tunnel.interface_ref",
                "interface_reference_authority",
            )
        };
        context[authority] = describe(path)?;
        let mut definitions: BTreeSet<_> = record_field_authority(path, authorities, ecs, inputs)?
            .1
            .into_iter()
            .collect();
        if let Some(source) = branch.predicate["binding"]["source"].as_str() {
            definitions.extend(record_field_authority(source, authorities, ecs, inputs)?.1);
            context["field_reference_authority"] = describe(source)?;
        }
        let kind = if branch.predicate["encoding"] == "ordered_object_array" {
            let prefix = format!("{}.", branch.target);
            let mut members = Vec::new();
            for member in branches
                .iter()
                .filter(|row| row.predicate["owner"] == role && row.target.starts_with(&prefix))
            {
                definitions
                    .extend(record_field_authority(&member.target, authorities, ecs, inputs)?.1);
                members.push(describe(&member.target)?);
            }
            if members.len() != 4 {
                return Err(invalid(
                    "Expected four typed interface port member authorities",
                ));
            }
            context["member_authorities"] = Value::Array(members);
            "object".into()
        } else {
            let (kind, files, raw) =
                anchored_linked_export::member_authority(branch, authorities, ecs, inputs)?;
            definitions.extend(files);
            anchored_linked_export::attach_raw_member_authority(context, raw);
            kind
        };
        return Ok((kind, definitions.into_iter().collect()));
    }
    if branch.role == SCAN_RAW_UID_ROLE {
        let (kind, definitions, raw) =
            anchored_linked_export::member_authority(branch, authorities, ecs, inputs)?;
        if let Some(raw) = raw {
            context["raw_long_authority"] = raw;
        }
        return Ok((kind, definitions));
    }
    if branch.role == SCAN_ROOT_ROLE {
        let mut definitions = BTreeSet::new();
        let mut members = Vec::new();
        let placement_fields = if branch.target == scan::REMEDIATION_OWNER {
            vec![scan::NATIVE_REF, "entity.target.ecspect.context.role"]
        } else {
            vec![scan::LAYOUT, scan::CLASSIFICATION]
        };
        for path in placement_fields {
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
            members.push(describe(path)?);
        }
        for member in branches
            .iter()
            .filter(|member| member.role != SCAN_ROOT_ROLE)
        {
            let (kind, files, raw) =
                anchored_linked_export::member_authority(member, authorities, ecs, inputs)?;
            let mut details = json!({"path":member.target,"type":kind,
                "nickel_definitions":files,"ecs_reference":ecs.field_provenance(&member.target, inputs)?});
            if let Some(raw) = raw {
                details["raw_long_authority"] = raw;
            }
            definitions.extend(files);
            members.push(details);
        }
        context["member_authorities"] = Value::Array(members);
        return Ok(("object".into(), definitions.into_iter().collect()));
    }
    if let Some(path) = branch.predicate["root_scope"]["field"].as_str() {
        context["scope_authority"] = describe(path)?;
    }
    if let Some(path) = branch.predicate["root_identity"]["layout_field"].as_str() {
        context["predicate"]["root_identity"]["layout_authority"] = describe(path)?;
    }
    if branch.role == METADATA_ROOT_ROLE {
        let mut definitions = BTreeSet::new();
        let mut members = Vec::new();
        for member in branches
            .iter()
            .filter(|member| member.role == METADATA_MEMBER_ROLE)
        {
            definitions.extend(record_field_authority(&member.target, authorities, ecs, inputs)?.1);
            members.push(describe(&member.target)?);
        }
        context["member_authorities"] = Value::Array(members);
        return Ok(("object".into(), definitions.into_iter().collect()));
    }
    if branch.role == "record_process_ancestry_root" {
        let mut definitions = BTreeSet::new();
        let mut members = Vec::new();
        let prefix = format!("{}.", branch.target);
        for member in branches.iter().filter(|member| {
            member.role == "record_process_ancestry_member" && member.target.starts_with(&prefix)
        }) {
            definitions.extend(record_field_authority(&member.target, authorities, ecs, inputs)?.1);
            members.push(describe(&member.target)?);
        }
        context["member_authorities"] = Value::Array(members);
        return Ok(("object".into(), definitions.into_iter().collect()));
    }
    if branch.role == "record_fresh_environment" {
        for field in ["separators", "capture_field"] {
            let path = branch.predicate[field]
                .as_str()
                .ok_or_else(|| invalid("environment authority path missing"))?;
            context["environment_authority"][field] = describe(path)?;
        }
    }
    if !matches!(
        branch.role,
        "record_fresh_root" | "record_fresh_enclosing_root"
    ) {
        let (kind, definitions, raw) =
            anchored_linked_export::member_authority(branch, authorities, ecs, inputs)?;
        anchored_linked_export::attach_raw_member_authority(context, raw);
        return Ok((kind, definitions));
    }
    let mut definitions = BTreeSet::new();
    if let Some(reference) = branch.predicate.get("root_reference_list") {
        let forward = reference["forward_path"]
            .as_str()
            .ok_or_else(|| invalid("fresh reference list authority path missing"))?;
        let paths = [
            ("forward_path", Some(forward)),
            ("inverse_path", reference["inverse_path"].as_str()),
        ];
        for (name, path) in paths
            .into_iter()
            .filter_map(|(name, path)| path.map(|path| (name, path)))
        {
            let authority = describe(path)?;
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
            context["root_reference_list_authority"][name] = authority;
        }
    }
    if let Some(path) = branch.predicate["root_scope"]["field"].as_str() {
        definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
    }
    if let Some(path) = branch.predicate["account_layout_field"].as_str() {
        definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
        context["account_layout_authority"] = describe(path)?;
    }
    let prefix = format!("{}.", branch.target);
    for member in branches.iter().filter(|r| {
        r.target.starts_with(&prefix)
            && !r.role.starts_with("record_linked_")
            // Inline container rows have separate branches for their typed leaves.
            && !matches!(r.role, "record_fresh_inline_array" | "record_fresh_nested_root")
            && r.field
                .strip_prefix(&branch.field)
                .is_some_and(|suffix| suffix.starts_with('.'))
    }) {
        let (_, files, raw) =
            anchored_linked_export::member_authority(member, authorities, ecs, inputs)?;
        definitions.extend(files);
        if let Some(raw) = raw {
            let leaves = context
                .as_object_mut()
                .ok_or_else(|| invalid("invalid fresh root authority context"))?
                .entry("raw_member_authorities")
                .or_insert_with(|| json!([]))
                .as_array_mut()
                .ok_or_else(|| invalid("invalid fresh root raw authorities"))?;
            leaves.push(raw);
        }
        if let Some(path) = member.predicate["root_identity"]["layout_field"].as_str() {
            definitions.extend(record_field_authority(path, authorities, ecs, inputs)?.1);
        }
    }
    Ok(("object".into(), definitions.into_iter().collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_syslog_export_qualifies_only_its_two_new_branches() -> Result<(), Error> {
        let group = |selection| FreshRecordGroup {
            id: "source_reporting_metadata".into(),
            meaning: "Reporting envelope".into(),
            records: json!({"reporting_metadata":selection}),
        };
        let historical = branches(&group(json!(true)))?;
        let candidate = branches(&group(json!("with_original_syslog_facility")))?;
        assert_eq!(historical.len(), 7);
        assert_eq!(candidate.len(), 9);
        let owners = json!([
            "event.ecspect.source_schema",
            "observer",
            "ecspect.target.observer"
        ]);
        assert_eq!(historical[0].predicate["owners"], owners);
        assert_eq!(
            candidate[0].predicate["owners"],
            json!([
                "event.ecspect.source_schema",
                "observer",
                "ecspect.target.observer",
                "log.syslog.facility"
            ])
        );
        for (old, new) in historical.iter().zip(&candidate).skip(1) {
            assert_eq!(old.field, new.field);
            assert_eq!(old.target, new.target);
            assert_eq!(old.role, new.role);
            assert_eq!(
                serde_json::to_vec(&old.predicate)?,
                serde_json::to_vec(&new.predicate)?
            );
            assert!(old.predicate.get("original_syslog_facility").is_none());
            assert_eq!(old.predicate["transformation"], "exact_copy");
        }
        for (row, source) in candidate[7..]
            .iter()
            .zip(["metadata.log_facility_id", "metadata.log_facility"])
        {
            assert_eq!(row.field, source);
            assert_eq!(
                row.predicate["original_syslog_facility"]["source_other_code"],
                99
            );
            assert_eq!(
                row.predicate["transformation"],
                "copy_original_standard_code_or_its_observed_matching_caption"
            );
        }
        Ok(())
    }

    #[test]
    fn fresh_root_authority_uses_projected_inline_members() -> Result<(), Error> {
        use std::collections::BTreeMap;

        let root = RecordProjectionBranch {
            field: "databucket".into(),
            target: "entity.target".into(),
            role: "record_fresh_root",
            predicate: json!({}),
        };
        let collections = [
            (
                "databucket.tags",
                "entity.target.ecspect.resource.tags",
                "key",
                "databucket.tags[].name",
                "record_fresh_inline_array",
            ),
            (
                "databucket.encryption_details",
                "entity.target.ecspect.encryption",
                "key_uid",
                "databucket.encryption_details.key_uid",
                "record_fresh_nested_root",
            ),
        ];
        let mut branches = Vec::new();
        let mut authorities = BTreeMap::new();
        for (source, target, leaf, source_leaf, role) in collections {
            let path = format!("{target}.{leaf}");
            branches.push(RecordProjectionBranch {
                field: source.into(),
                target: target.into(),
                role,
                predicate: json!({"member_authorities":[path]}),
            });
            branches.push(RecordProjectionBranch {
                field: source_leaf.into(),
                target: path.clone(),
                role: "record_fresh_member",
                predicate: json!({}),
            });
            authorities.insert(
                path,
                RecordFieldAuthority {
                    kind: "keyword".into(),
                    ecs_reuse: None,
                    definitions: BTreeSet::from([format!("{leaf}.ncl")]),
                },
            );
        }
        let ecs = crate::ecs::EcsReference::load()?;
        let inputs = crate::snapshot::Snapshot {
            sha256: String::new(),
            files: BTreeMap::new(),
            bytes: 0,
        };
        let describe =
            |branch: &RecordProjectionBranch,
             authorities: &BTreeMap<String, RecordFieldAuthority>| {
                target_authority(
                    branch,
                    &branches,
                    authorities,
                    &ecs,
                    &inputs,
                    &mut json!({}),
                )
            };
        assert_eq!(
            describe(&root, &authorities)?,
            (
                "object".into(),
                vec!["key.ncl".into(), "key_uid.ncl".into()]
            )
        );
        for (row, module) in [(0, "key.ncl"), (2, "key_uid.ncl")] {
            assert_eq!(
                describe(&branches[row], &authorities)?,
                ("object".into(), vec![module.into()])
            );
        }
        authorities.remove("entity.target.ecspect.resource.tags.key");
        assert!(describe(&root, &authorities).is_err());
        Ok(())
    }

    #[test]
    fn inventory_user_csv_retains_account_and_person_slot_positions() -> Result<(), Error> {
        let group = FreshRecordGroup {
            id: "inventory".into(),
            meaning: "reported user identity".into(),
            records: json!({"source_path":["user"],"source_object":"user","target_collection":"user",
            "fields":[],"linked_records":[],"identity_layout":{
                "uid":{"field":"id","discriminator":"ecspect.identity.layout",
                    "scalar":{"source":"uid","encoding":"text"},
                    "tuples":[{"layout":"producer_account_numeric","slots":[
                        {"source":"uid","encoding":"text"},{"source":"account.uid","encoding":"text"},
                        {"source":"account.uid_numeric","encoding":"long_decimal"}]}]},
                "name":{"field":"name","discriminator":"ecspect.identity.name_layout",
                    "scalar":{"source":"name","encoding":"text"},"tuples":[]},
                "account":{"discriminator":"ecspect.account.identity_layout","cases":[]}
            }}),
        };
        let rows = branches(&group)?;
        let numeric = rows
            .iter()
            .find(|row| row.field == "user.account.uid_numeric")
            .ok_or_else(|| invalid("account numeric identity row missing"))?;
        assert_eq!(numeric.target, "user.id");
        assert_eq!(
            numeric.predicate["root_identity"],
            json!({
                "layout_field":"user.ecspect.identity.layout",
                "placements":[{"layout":"producer_account_numeric","encoding":"long_decimal",
                    "value_pointer_suffix":"/2"}]
            })
        );
        let person = rows
            .iter()
            .find(|row| row.field == "user.uid")
            .ok_or_else(|| invalid("user identity row missing"))?;
        assert_eq!(
            person.predicate["root_identity"]["placements"],
            json!([
                {"layout":null,"encoding":"text","value_pointer_suffix":""},
                {"layout":"producer_account_numeric","encoding":"text","value_pointer_suffix":"/0"}
            ])
        );
        Ok(())
    }

    #[test]
    fn inline_policy_export_identifies_the_actual_leaf_and_preserves_the_group_pair()
    -> Result<(), Error> {
        let fixture: Value = serde_json::from_slice(include_bytes!(
            "../../../../fixtures/conversion/authorization/fixture.json"
        ))?;
        let mut records = fixture["existing_link_attempt"].clone();
        let policy = records["linked_records"][0]
            .as_object_mut()
            .ok_or_else(|| invalid("policy fixture missing"))?;
        policy.remove("owner_endpoint");
        policy.remove("target_endpoint");
        policy.insert(
            "inline_reference".into(),
            json!({
                "source":"event.ecspect.security_control.authorizations.policy_ref",
                "select_alternative":true
            }),
        );
        let group = FreshRecordGroup {
            id: "authorizations".into(),
            meaning: "Preserve reported policy occurrences".into(),
            records,
        };
        let rows = branches(&group)?;
        let reference = rows
            .iter()
            .find(|row| row.role == "record_linked_inline_reference")
            .ok_or_else(|| invalid("inline association export missing"))?;
        assert_eq!(reference.field, "authorizations.policy");
        assert_eq!(
            reference.target,
            "event.ecspect.security_control.authorizations.policy_ref"
        );
        assert_eq!(
            reference.predicate["target_encoding"],
            "canonical_object_pointer"
        );
        assert_eq!(
            reference.predicate["target_occurrence"],
            "always_append_under_new_source_root"
        );
        let chain = &reference.predicate["linked_ancestry"];
        assert_eq!(
            chain[0]["binding"],
            json!({
                "kind":"inline_reference", "name":"security_control_authorization_policy",
                "source":"event.ecspect.security_control.authorizations.policy_ref",
                "owner":"event.ecspect.security_control.authorizations",
                "target":"entity.target", "select_alternative":true
            })
        );
        assert!(
            !rows
                .iter()
                .any(|row| row.target == "security_control_authorization_policy")
        );
        let pair = rows
            .iter()
            .find(|row| {
                row.field == "authorizations.policy.group"
                    && row.role == "record_linked_association"
            })
            .ok_or_else(|| invalid("group association missing"))?;
        assert_eq!(
            pair.target,
            "ecspect.target.classification_policy_group_link"
        );
        assert_eq!(
            pair.predicate["target_encoding"],
            "canonical_pointer_pair_row"
        );
        assert_eq!(pair.predicate["linked_ancestry"][0], chain[0]);
        assert_eq!(
            pair.predicate["linked_ancestry"][1]["binding"],
            json!({
                "table":"ecspect.target.classification_policy_group_link",
                "owner_endpoint":{"field":"policy_ref","pool":"entity.target"},
                "target_endpoint":{"field":"group_ref","pool":"group"}
            })
        );
        // Minimal metadata vocabulary; event/source validation is tested independently.
        let source = json!({"objects":{
            "authorization":{"attributes":{"policy":{"description":"Reported policy","requirement":"optional"}}},
            "policy":{"attributes":{"group":{"description":"Reported policy group","requirement":"optional"}}},
            "group":{"attributes":{"name":{"description":"Group name","requirement":"optional"}}}
        }});
        let info = metadata(
            &group,
            reference,
            &source["objects"]["authorization"]["attributes"]["policy"],
            &source,
        )?;
        assert_eq!(
            info["binding_applicability"],
            "inline_reference_exact_target_in_completed_candidate"
        );
        assert_eq!(
            info["linked_record"]["reference_storage"],
            "inline_on_fresh_owner"
        );
        assert_eq!(
            info["missing_target"],
            "append_new_record_and_inline_reference"
        );
        assert_eq!(
            info["linked_record"]["existing_scalar_pool"],
            "wrap_object_when_appending_and_native_relations_remain_valid"
        );
        assert_eq!(info["context_relocations"]["reference_rewriting"], "none");
        assert_eq!(
            info["context_relocations"]["invalidated_native_relation"],
            "atomic_refusal"
        );
        let nested = metadata(
            &group,
            pair,
            &source["objects"]["policy"]["attributes"]["group"],
            &source,
        )?;
        assert_eq!(
            nested["linked_ancestry"][0]["binding"]["kind"],
            "inline_reference"
        );
        assert_eq!(
            nested["binding_applicability"],
            "linked_record_endpoints_in_completed_candidate"
        );
        assert_eq!(
            nested["linked_record"]["replay"],
            "no_original_occurrence_reuse_under_fresh_roots"
        );
        Ok(())
    }
    #[test]
    fn source_deprecation_stays_on_the_contact_location_isp() -> Result<(), Error> {
        let records: Value = serde_json::from_slice(include_bytes!(
            "../../../../fixtures/conversion/whois/fresh-declaration.json"
        ))?;
        let reference: Value = serde_json::from_slice(include_bytes!(
            "../../../../fixtures/conversion/whois/geo-reference.json"
        ))?;
        let group = FreshRecordGroup {
            id: "whois".into(),
            meaning: "Keep the reported contact owner".into(),
            records,
        };
        let rows = branches(&group)?;
        for (path, object, field, target, deprecated) in [
            (
                "osint.whois.domain_contacts.location.isp",
                "location",
                "isp",
                "entity.target.ecspect.location.isp_name",
                true,
            ),
            (
                "osint.whois.isp",
                "whois",
                "isp",
                "entity.target.ecspect.whois.isp",
                false,
            ),
            (
                "osint.whois.domain_contacts.location.provider",
                "location",
                "provider",
                "entity.target.ecspect.location.provider",
                false,
            ),
        ] {
            let row = rows
                .iter()
                .find(|row| row.field == path)
                .ok_or_else(|| invalid("missing contact location export"))?;
            assert_eq!(row.target, target);
            let info = metadata(
                &group,
                row,
                &reference["objects"][object]["attributes"][field],
                &reference,
            )?;
            if deprecated {
                assert_eq!(
                    info["source_form_deprecated"]["since"], "1.5.0",
                    "source deprecation missing from contact location ISP export"
                );
                assert_eq!(
                    info["source_form_deprecated"]["superseded_by"],
                    json!(["network_endpoint.isp", "whois.isp"])
                );
                assert_eq!(
                    info["linked_ancestry"][1]["source_record"],
                    "domain_contact"
                );
            } else {
                assert!(info["source_form_deprecated"].is_null());
            }
        }
        Ok(())
    }
    #[test]
    fn opaque_values_do_not_publish_inferred_scalar_object_rows() -> Result<(), Error> {
        let records: Vec<AnchoredLinkedRecord> = serde_json::from_value(json!([{
            "source":"details", "source_record":"details", "target_collection":"entity.target",
            "scope":["ecspect.context.role","details"], "binding":"ecspect.target.details_link",
            "owner_endpoint":"owner_ref", "target_endpoint":"details_ref",
            "fields":[{"source":"payload", "target":"raw", "source_encoding":{"kind":"json_value","max_bytes":65536}}]
        }]))?;
        let mut rows = Vec::new();
        anchored_linked_export::branches(
            &records,
            ("osint", "osint"),
            "threat.indicator",
            &[],
            &mut rows,
        );
        assert!(!rows.iter().any(|r| r.role == "record_linked_scalar_object"));
        assert!(rows.iter().any(|r| r.field == "osint.details.payload"
            && r.predicate["payload_normalization"] == "not_certified"));
        Ok(())
    }
    #[test]
    fn scalar_object_rows_expose_partial_coverage_without_object_equivalence() -> Result<(), Error>
    {
        let records: Value = serde_json::from_slice(include_bytes!(
            "../../../../fixtures/conversion/whois/fresh-declaration.json"
        ))?;
        let source: Value = serde_json::from_slice(include_bytes!(
            "../../../../fixtures/conversion/whois/geo-reference.json"
        ))?;
        let group = FreshRecordGroup {
            id: "whois".into(),
            meaning: "Declared nested ownership".into(),
            records,
        };
        let rows = branches(&group)?;
        for (path, owner, source_record, missing) in [
            (
                "osint.whois.autonomous_system",
                "whois",
                "autonomous_system",
                json!([]),
            ),
            (
                "osint.whois.domain_contacts.location",
                "domain_contact",
                "location",
                json!([
                    "aerial_height",
                    "geodetic_altitude",
                    "geodetic_vertical_accuracy",
                    "horizontal_accuracy",
                    "pressure_altitude",
                ]),
            ),
        ] {
            let row = rows
                .iter()
                .find(|r| r.field == path && r.role == "record_linked_scalar_object")
                .ok_or_else(|| invalid("missing explicit scalar object projection row"))?;
            assert_eq!(row.target, "entity.target");
            let mut anchored = json!({});
            anchored_linked_export::metadata(row, &source, &mut anchored)?;
            assert_eq!(
                anchored["source_absent_existing_target"],
                "managed_descendant_presence_checked_independently",
                "scalar parent absence must not forbid its existing linked owner"
            );
            assert_eq!(row.predicate["whole_object_equivalence"], "not_established");
            assert_eq!(row.predicate["additional_record_allocation"], false);
            let field = if source_record == "location" {
                "location"
            } else {
                "autonomous_system"
            };
            let info = metadata(
                &group,
                row,
                &source["objects"][owner]["attributes"][field],
                &source,
            )?;
            assert_eq!(info["scalar_object"]["object"], source_record);
            assert_eq!(info["scalar_object"]["unconverted_direct_members"], missing);
            assert_eq!(
                info["scalar_object"]["constraints"],
                source["objects"][source_record]["constraints"]
            );
            let members = row.predicate["member_projections"]
                .as_array()
                .ok_or_else(|| invalid("projection members missing"))?;
            assert!(members.iter().all(|m| {
                m["source"]
                    .as_str()
                    .is_some_and(|p| p.starts_with(&format!("{path}.")))
            }));
            assert_eq!(
                info["linked_ancestry"]
                    .as_array()
                    .and_then(|a| a.last())
                    .map(|v| &v["source_record"]),
                Some(&json!(owner))
            );
        }
        Ok(())
    }
    #[test]
    fn fresh_metadata_preserves_singleton_ids_enums_and_every_whois_contact_member()
    -> Result<(), Error> {
        let records: Value = serde_json::from_slice(include_bytes!(
            "../../../../fixtures/conversion/whois/fresh-declaration.json"
        ))?;
        let reference: Value = serde_json::from_slice(include_bytes!(
            "../../../../fixtures/conversion/whois/geo-reference.json"
        ))?;
        let group = FreshRecordGroup {
            id: "whois".into(),
            meaning: "explicit source occurrences".into(),
            records,
        };
        let rows = branches(&group)?;
        assert_eq!(rows.len(), 55);
        let uid = rows
            .iter()
            .find(|r| r.field == "osint.uid")
            .ok_or_else(|| invalid("UID branch missing"))?;
        assert_eq!(uid.predicate["target_encoding"], "singleton_text_array");
        assert_eq!(uid.predicate["value_pointer_suffix"], "/0");
        let types = rows
            .iter()
            .find(|r| r.role == "record_fresh_enum_unmapped")
            .ok_or_else(|| invalid("type preservation missing"))?;
        assert_eq!(
            types.predicate["in"],
            json!([0, 99, 1, 3, 4, 6, 10, 13, 14])
        );
        for (owner, prefix) in [
            ("whois", "osint.whois."),
            ("domain_contact", "osint.whois.domain_contacts."),
        ] {
            for key in reference["objects"][owner]["attributes"]
                .as_object()
                .ok_or_else(|| invalid("reference owner missing"))?
                .keys()
            {
                let path = format!("{prefix}{key}");
                assert!(rows.iter().any(|r| r.field == path), "{path}");
            }
        }
        let row = rows
            .iter()
            .find(|r| r.field == "osint.whois.domain_contacts.location.lat")
            .ok_or_else(|| invalid("coordinate branch missing"))?;
        let info = metadata(
            &group,
            row,
            &reference["objects"]["location"]["attributes"]["lat"],
            &reference,
        )?;
        assert_eq!(
            info["linked_ancestry"][1]["source_record"],
            "domain_contact"
        );
        assert_eq!(
            info["linked_record"]["replay"],
            "no_original_occurrence_reuse_under_fresh_roots"
        );
        assert_eq!(
            info["fresh_preconditions"]["publication_idempotency"],
            "not_established"
        );
        Ok(())
    }
}

// To be appended to fresh_record_export.rs for the Task 2 RED before implementation.
#[cfg(test)]
mod assignee_export_tests {
    use super::*;

    #[test]
    fn assignee_root_export_explains_identity_role_and_assignment_without_linked_ancestry()
    -> Result<(), Error> {
        let fixture: Value = serde_json::from_slice(include_bytes!(
            "../../../../fixtures/conversion/assignee-group/fixture.json"
        ))?;
        let contract: Value = serde_json::from_slice(include_bytes!(
            "../../../../fixtures/conversion/assignee-group/csv-contract.json"
        ))?;
        let group = FreshRecordGroup {
            id: "assignee_group".into(),
            meaning: "Preserve the reported assignee group and exact assignment".into(),
            records: fixture["declaration"].clone(),
        };
        let rows = branches(&group)?;
        let expected = contract["rows"]
            .as_array()
            .ok_or_else(|| invalid("expected rows missing"))?;
        assert_eq!(rows.len(), 11);
        for wanted in expected {
            let matching: Vec<_> = rows
                .iter()
                .filter(|row| {
                    wanted["source"].as_str() == Some(row.field.as_str())
                        && wanted["target"].as_str() == Some(row.target.as_str())
                        && wanted["role"].as_str() == Some(row.role)
                })
                .collect();
            assert_eq!(matching.len(), 1, "missing or duplicate {wanted}");
        }
        for row in &rows {
            assert_eq!(
                row.predicate["root_scope"],
                json!({"field":"group.ecspect.context.role","value":"assignee_group"})
            );
            assert!(row.predicate.get("linked_ancestry").is_none());
            assert!(row.predicate.get("linked_identity").is_none());
            let info = metadata(&group, row, &json!({"requirement":"optional"}), &json!({}))?;
            assert!(
                info.get("linked_record").is_none(),
                "root described as linked child: {info}"
            );
            assert_eq!(info["root_reference"], group.records["root_reference"]);
            assert_eq!(info["existing_reference"], "refused_when_source_present");
            assert_eq!(info["source_absent_existing_target"], "preserved");
            assert_eq!(
                info["context_relocations"]["invalidated_native_relation"],
                "atomic_refusal"
            );
            assert_eq!(
                info["fresh_preconditions"]["publication_idempotency"],
                "not_established"
            );
        }
        let numeric = rows
            .iter()
            .find(|r| r.field == "assignee_group.uid_numeric")
            .ok_or_else(|| invalid("numeric identity row missing"))?;
        assert_eq!(numeric.predicate["minimum"], i64::MIN);
        assert_eq!(numeric.predicate["maximum"], i64::MAX);
        assert_eq!(numeric.predicate["requires_source"], "assignee_group.uid");
        let identity = &numeric.predicate["root_identity"];
        assert_eq!(identity["target_field"], "group.id");
        assert_eq!(identity["layout_field"], "group.ecspect.identity.layout");
        let forms = identity["representations"]
            .as_array()
            .ok_or_else(|| invalid("identity forms missing"))?;
        assert_eq!(forms.len(), 5);
        let full = forms
            .iter()
            .find(|r| r["tag"] == "producer_alternate_numeric")
            .ok_or_else(|| invalid("full identity missing"))?;
        assert_eq!(
            full["positions"],
            json!([
                {"source":"assignee_group.uid","position":0,"slot_encoding":"scalar_text"},
                {"source":"assignee_group.uid_alt","position":1,"slot_encoding":"scalar_text"},
                {"source":"assignee_group.uid_numeric","position":2,"slot_encoding":"signed_decimal_text"}
            ])
        );
        let assignment = rows
            .iter()
            .find(|r| r.role == "record_fresh_reference")
            .ok_or_else(|| invalid("assignment row missing"))?;
        assert_eq!(
            assignment.predicate["binding"],
            json!({"kind":"root_reference","name":"finding_assignee_group","source":"event.ecspect.finding_context.assignee_group_ref","target":"group"})
        );
        assert_eq!(
            assignment.predicate["target_encoding"],
            "canonical_object_pointer"
        );
        assert_eq!(
            assignment.predicate["target_occurrence"],
            "new_root_pointer"
        );
        let marker = rows
            .iter()
            .find(|r| r.role == "record_fresh_presence_constant")
            .ok_or_else(|| invalid("privilege marker missing"))?;
        assert_eq!(marker.predicate["when"], "source_member_present");
        assert_eq!(marker.predicate["constant"], "reported");
        Ok(())
    }
}

#[cfg(test)]
mod policy_export_tests {
    use super::*;

    #[test]
    fn fresh_policy_metadata_preserves_boolean_json_and_explicit_binding() -> Result<(), Error> {
        let group = FreshRecordGroup {
            id: "policy".into(),
            meaning: "Reported policy".into(),
            records: json!({"source_path":["policy"],"source_object":"policy","target_collection":"rule",
                "fields":[{"source":"data","target":"ecspect.definition.data_json",
                    "source_encoding":{"kind":"json_value","max_bytes":65536}}],
                "booleans":[{"source":"is_applied","target":"ecspect.definition.is_applied"}],
                "linked_records":[],"scope":["ecspect.analytic.context","generating_policy"],
                "root_reference":{"field":"event.ecspect.security_control.policy_ref",
                    "binding":"security_control_policy_ref","select_alternative":true}}),
        };
        let rows = branches(&group)?;
        let boolean = rows
            .iter()
            .find(|row| row.field == "policy.is_applied")
            .ok_or_else(|| invalid("policy boolean missing from export"))?;
        assert_eq!(boolean.target, "rule.ecspect.definition.is_applied");
        assert_eq!(boolean.role, "record_fresh_member");
        assert_eq!(boolean.predicate["source_encoding"], "boolean");
        assert_eq!(boolean.predicate["target_encoding"], "boolean");
        assert_eq!(boolean.predicate["transformation"], "copy_boolean");
        assert_eq!(boolean.predicate["values"], json!([false, true]));
        let payload = rows
            .iter()
            .find(|row| row.field == "policy.data")
            .ok_or_else(|| invalid("policy data missing from export"))?;
        assert_eq!(payload.predicate["target_encoding"], "opaque_json_text");
        assert_eq!(
            payload.predicate["transformation"],
            "encode_opaque_exact_json_text"
        );
        assert_eq!(payload.predicate["max_bytes"], 65536);
        assert_eq!(payload.predicate["number_tokens"], "preserved");
        assert_eq!(payload.predicate["null"], "encoded_as_json_text");
        assert_eq!(payload.predicate["literal_keys"], "preserved");
        assert_eq!(payload.predicate["payload_normalization"], "not_certified");
        let reference = rows
            .iter()
            .find(|row| row.role == "record_fresh_reference")
            .ok_or_else(|| invalid("policy reference missing from export"))?;
        assert_eq!(reference.predicate["binding"]["select_alternative"], true);
        assert_eq!(reference.predicate["binding"]["target"], "rule");
        // Existing exact bindings keep their previous metadata identity.
        let mut exact = group;
        exact.records["root_reference"]
            .as_object_mut()
            .ok_or_else(|| invalid("reference missing"))?
            .remove("select_alternative");
        let previous = branches(&exact)?;
        let exact_reference = previous
            .iter()
            .find(|row| row.role == "record_fresh_reference")
            .ok_or_else(|| invalid("exact reference missing"))?;
        assert!(
            exact_reference.predicate["binding"]
                .get("select_alternative")
                .is_none()
        );
        Ok(())
    }
}

#[cfg(test)]
mod firewall_integer_metadata_tests {
    use super::*;

    #[test]
    fn fresh_integer_rows_keep_exact_domains_alternatives_and_source_units() -> Result<(), Error> {
        let group: FreshRecordGroup = serde_json::from_value(json!({
            "id":"firewall_rule", "meaning":"Triggering firewall control rule facts",
            "records":{
                "source_path":["firewall_rule"], "source_object":"firewall_rule",
                "target_collection":"rule", "scope":["ecspect.analytic.context","generating_rule"],
                "fields":[], "linked_records":[],
                "integers":[
                    {"source":"duration","target":"ecspect.firewall.duration_ms"},
                    {"source":"rate_limit","target":"ecspect.firewall.rate_limit",
                     "decimal":{"target":"ecspect.firewall.rate_limit_decimal","max_bytes":32766}}
                ]
            }
        }))?;
        let rows = branches(&group)?;
        let integers: Vec<_> = rows
            .iter()
            .filter(|r| r.role.starts_with("record_fresh_integer_"))
            .collect();
        assert_eq!(integers.len(), 3);
        for row in &integers {
            assert_eq!(row.predicate["unit_conversion"], "none");
            assert_eq!(row.predicate["fraction"], "refused");
            assert_eq!(
                row.predicate["root_scope"],
                json!({"field":"rule.ecspect.analytic.context","value":"generating_rule"})
            );
            assert_eq!(
                row.predicate["target_occurrence"],
                "always_append_under_new_source_root"
            );
        }
        let duration = integers
            .iter()
            .find(|r| r.field == "firewall_rule.duration")
            .ok_or_else(|| invalid("missing duration row"))?;
        assert_eq!(duration.role, "record_fresh_integer_numeric");
        assert_eq!(duration.target, "rule.ecspect.firewall.duration_ms");
        assert_eq!(duration.predicate["source_domain"], "signed_64_bit");
        assert_eq!(duration.predicate["out_of_range"], "refused");
        assert_eq!(duration.predicate["minimum"], json!(i64::MIN));
        assert_eq!(duration.predicate["maximum"], json!(i64::MAX));
        let numeric = integers
            .iter()
            .find(|r| {
                r.field == "firewall_rule.rate_limit" && r.role == "record_fresh_integer_numeric"
            })
            .ok_or_else(|| invalid("missing rate numeric row"))?;
        assert_eq!(numeric.predicate["when"], "fits_signed_64_bit");
        assert_eq!(
            numeric.predicate["alternative_must_be_absent"],
            "rule.ecspect.firewall.rate_limit_decimal"
        );
        let decimal = integers
            .iter()
            .find(|r| r.role == "record_fresh_integer_decimal")
            .ok_or_else(|| invalid("missing decimal row"))?;
        assert_eq!(decimal.predicate["when"], "outside_signed_64_bit");
        assert_eq!(decimal.predicate["source_domain"], "unbounded_integer");
        assert_eq!(decimal.predicate["max_decimal_bytes"], 32766);
        assert_eq!(
            decimal.predicate["target_encoding"],
            "canonical_decimal_text"
        );
        assert_eq!(
            decimal.predicate["alternative_must_be_absent"],
            "rule.ecspect.firewall.rate_limit"
        );
        let attribute = json!({"caption":"Duration Milliseconds","description":"The rule response time duration, usually used for challenge completion time.","type":"long_t","requirement":"optional"});
        let exported = metadata(&group, duration, &attribute, &Value::Null)?;
        assert_eq!(exported["source_caption"], "Duration Milliseconds");
        Ok(())
    }
}

#[cfg(test)]
mod reference_list_tests {
    use super::*;

    #[test]
    fn observable_parent_csv_retains_both_generated_reference_paths() -> Result<(), Error> {
        let group = FreshRecordGroup {
            id: "observable_list".into(),
            meaning: "Keep separate occurrences and their event owner.".into(),
            records: json!({
                "source_path": ["observables"], "source_object": "observable",
                "target_collection": "event.ecspect.observable_observation",
                "fields": [{"source":"name","target":"reported_path"}],
                "linked_records": [],
                "root_reference_list": {
                    "binding": "event_observable_list",
                    "field": "event.ecspect.observable_context.observable_refs",
                    "inverse_field": "parent_ref"
                }
            }),
        };
        let rows = branches(&group)?;
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].role, "record_fresh_root");
        assert_eq!(
            rows[0].predicate["root_reference_list"],
            json!({
                "binding": "event_observable_list",
                "forward_path": "event.ecspect.observable_context.observable_refs",
                "inverse_path": "event.ecspect.observable_observation.parent_ref",
                "order": "source_occurrence_order_after_preserved_context_prefix",
                "verification": "exact_native_links_before_publication"
            })
        );
        let metadata = metadata(&group, &rows[0], &json!({"is_array":true}), &json!({}))?;
        assert_eq!(
            metadata["missing_target"],
            "append_new_root_and_reference_list"
        );
        assert_eq!(
            metadata["existing_reference"],
            "preserved_as_ordered_prefix"
        );
        assert_eq!(metadata["source_absent_existing_target"], "preserved");
        Ok(())
    }
}

fn typed_interface_role(branch: &RecordProjectionBranch) -> Option<&str> {
    branch.predicate["owner"]
        .as_str()
        .filter(|role| matches!(*role, DHCP_RELAY_ROLE | TUNNEL_INTERFACE_ROLE))
}
