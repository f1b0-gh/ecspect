//! CSV branches of the compiled peer constructor.
use super::{Error, RecordFieldAuthority, RecordProjectionBranch, invalid};
use crate::conversion::PeerRecordGroup;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

pub(super) const DETAIL_OWNER: &str = "objects/extensions/endpoint_reported_details";
const DETAIL_ROOT: &str = "ecspect.target.endpoint_observation.reported_details";

/// A prepared placement can describe a whole reported object and also enumerate
/// its members. Only the terminal projections carry registered field metadata.
/// Prove every terminal against the same owner before certifying any parent.
pub(super) fn detail_containers<'a>(
    group: &PeerRecordGroup,
    authorities: &BTreeMap<String, RecordFieldAuthority>,
    module: &'a str,
) -> Result<BTreeMap<String, &'a str>, Error> {
    let targets: BTreeSet<_> = group.detail_members().map(|(_, target)| target).collect();
    let mut containers = BTreeMap::new();
    for target in &targets {
        let path = format!("{DETAIL_ROOT}.{target}");
        let prefix = format!("{target}.");
        let has_members = targets
            .range(prefix.as_str()..)
            .next()
            .is_some_and(|next| next.starts_with(&prefix));
        let authority = authorities.get(&path);
        if has_members {
            if authority.is_some() {
                return Err(invalid(format!(
                    "reported peer object {path} collides with field metadata"
                )));
            }
            containers.insert(path, module);
        } else if !authority.is_some_and(|a| {
            a.definitions.len() == 1
                && a.definitions.contains(module)
                && !matches!(a.kind.as_str(), "object" | "nested")
        }) {
            return Err(invalid(format!(
                "reported peer leaf {path} lacks its current owner"
            )));
        }
    }
    Ok(containers)
}

pub(super) fn object_authority(
    target: &str,
    attribute: &serde_json::Value,
    module: &str,
) -> Result<(String, Vec<String>), Error> {
    if attribute["type"] != "object_t" {
        return Err(invalid(format!(
            "reported peer object {target} requires an object source"
        )));
    }
    Ok(("object".to_owned(), vec![module.to_owned()]))
}

pub(super) fn branches(group: &PeerRecordGroup) -> Vec<RecordProjectionBranch> {
    let mut rows = Vec::new();
    let pool = "ecspect.target.endpoint_observation";
    for (root, owner) in group.roles() {
        if root == PeerRecordGroup::OBSERVATION_SOURCE {
            let target = PeerRecordGroup::OBSERVATION_TARGET;
            let mut emit = |field: String, path: String, role, details| {
                rows.push(RecordProjectionBranch {
                    field, target: path, role,
                    predicate: json!({
                        "source_cardinality":"singleton",
                        "source_kind":"network_endpoint",
                        "native_scope":"third_party",
                        "source_position":{"field":"observation_point_id","code":3},
                        "target_position":{"field":"event.ecspect.network_observation.point","value":"neither"},
                        "peer_anchor":["ip","hostname"],
                        "details":details
                    }),
                });
            };
            emit(
                root.into(),
                target.into(),
                "observation_endpoint",
                json!({
                    "existing_occurrence_requires_exact_supported_members":true
                }),
            );
            for (member, _, _) in PeerRecordGroup::members() {
                emit(
                    format!("{root}.{member}"),
                    format!("{target}.{member}"),
                    "native_value",
                    json!({}),
                );
            }
            continue;
        }
        let nested = PeerRecordGroup::is_evidence_field(root);
        let download = root == PeerRecordGroup::DOWNLOAD_SOURCE;
        let mut add = |field: &str, target, role, details| {
            rows.push(RecordProjectionBranch {
                field: if field.is_empty() {
                    root.into()
                } else {
                    format!("{root}.{field}")
                },
                target,
                role,
                predicate: if download {
                json!({
                    "source_cardinality":"singleton_per_file","source_kind":"network_endpoint",
                    "native_scope":"source","peer_anchor":["ip","hostname"],
                    "association":{"id":group.id,"source":"file.path","target":"file.path",
                                   "unique":true,"scope":"explicit_file_in_same_event"},
                    "reported_download":true,"replay":"exact_existing_role_carrier_and_members",
                    "details":details,
                })
            } else if nested {
                    json!({
                        "source_cardinality":"singleton_per_evidence", "evidence_cardinality":"array",
                        "source_kind":"network_endpoint", "native_scope":owner, "peer_anchor":["ip","hostname"],
                        "association":{"id":group.id,"source":"evidences.uid","target":"ecspect.target.finding_evidence.identifier",
                                       "unique":true,"carriers":"one_per_endpoint"},
                        "replay":"exact_existing_role_carrier_and_members", "details":details,
                    })
                } else {
                    json!({"source_cardinality":"singleton","native_scope":owner,
                        "source_kind":"network_endpoint","peer_anchor":["ip","hostname"],
                        "nonempty_existing_owner_requires_agreeing_anchor":true,"details":details})
                },
            });
        };
        if download {
            add(
                "",
                "file.ecspect.download.source_endpoint_ref".into(),
                "file_download_reference",
                json!({"pool":pool,"binding":"file_download_source_endpoint"}),
            );
        } else if let Some(leaf) = root.strip_prefix("evidences.") {
            add(
                "",
                format!("ecspect.target.finding_evidence.{leaf}_ref"),
                "evidence_reference",
                json!({"pool":pool,"binding":format!("finding_evidence_{leaf}")}),
            );
        } else {
            add(
                "",
                format!("ecspect.target.event.{root}_ref"),
                "event_reference",
                json!({"pool":pool,"binding":if owner == "source" {"event_src_endpoint"} else {"event_dst_endpoint"}}),
            );
        }
        add(
            "",
            format!("{pool}.native_ref"),
            "native_owner_reference",
            json!({"points_to":owner,"binding":format!("endpoint_{owner}_owner")}),
        );
        for (source, target) in group.detail_members() {
            let manager_chain =
                target == "owner_manager_chain" || target.starts_with("owner_manager_chain.");
            let fact = target
                .strip_prefix("owner_manager_chain.")
                .unwrap_or(target);
            let when = match fact {
                "owner_manager_chain" => "ordered_manager_chain_nearest_first",
                "namespace_pid" => "fits_signed_64_bit",
                "namespace_pid_decimal" => "outside_signed_64_bit",
                "pool.uid_numeric" => "reported_with_textual_pool_uid",
                "owner.uid_numeric"
                | "owner.account.uid_numeric"
                | "owner.groups.uid_numeric"
                | "owner.org.uid_numeric" => "reported_with_textual_owner_uid",
                "owner.risk_score" => "fits_signed_64_bit",
                "owner.risk_score_decimal" => "outside_signed_64_bit",
                "owner.programmatic_credentials.last_used_time"
                | "owner.programmatic_credentials.last_used_time_dt" => {
                    "reported_credential_time_agrees_with_paired_representation"
                }
                "container.image.uid_numeric" => "reported_numeric_form_of_image_uid",
                _ if target.starts_with("container.") || target == "container" => {
                    "matching_reported_container_occurrence"
                }
                "os.cpu_bits" | "os.sp_ver" => "fits_signed_64_bit",
                "os.cpu_bits_decimal" | "os.sp_ver_decimal" => "outside_signed_64_bit",
                _ if target.starts_with("hw_info.") && target.ends_with("_decimal") => {
                    "outside_signed_64_bit"
                }
                _ if target.starts_with("hw_info.")
                    && group
                        .detail_members()
                        .any(|(member, other)| member == source && other.ends_with("_decimal")) =>
                {
                    "fits_signed_64_bit"
                }
                "location.point" | "owner_directory.location.point" => {
                    "complete_agreeing_coordinate_pair"
                }
                "location.latitude_decimal"
                | "location.longitude_decimal"
                | "owner_directory.location.latitude_decimal"
                | "owner_directory.location.longitude_decimal" => "reported_single_axis",
                _ if fact.starts_with("owner_directory.")
                    && (fact.ends_with("_time") || fact.ends_with("_time_dt")) =>
                {
                    "reported_directory_time_agrees_with_paired_representation"
                }
                _ => "valid_reported_value",
            };
            let mut details = json!({"source_owner":"exact_anchored_peer_occurrence","when":when,
                   "encoding":match fact {
                       "location.point" | "owner_directory.location.point" => "longitude_latitude_exact_numbers",
                       "location.latitude_decimal" | "location.longitude_decimal"
                           | "owner_directory.location.latitude_decimal" | "owner_directory.location.longitude_decimal" => "original_decimal_token",
                       _ if target.ends_with("_decimal") => "canonical_decimal_text",
                       _ => "exact_typed_value",
                   },
                   "identity_witness":false});
            if manager_chain {
                details["recursive_source_edge"] = json!("ldap_person.manager");
                details["target_order"] = json!("nearest_first");
            }
            add(
                source,
                format!("{DETAIL_ROOT}.{target}"),
                "reported_endpoint_detail",
                details,
            );
        }
        for (source, carrier, reference) in PeerRecordGroup::members() {
            let field = format!("{owner}.{carrier}");
            let equality = match source {
                "ip" => "parsed_ip",
                "hostname" => "exact_text",
                _ => "exact_integer_0_to_65535",
            };
            add(
                source,
                field.clone(),
                "native_value",
                json!({"equality":equality}),
            );
            add(
                source,
                format!("{pool}.{reference}"),
                "member_reference",
                json!({"points_to":field,"binding":format!("endpoint_{reference}")}),
            );
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observation_export_preserves_parent_condition_without_a_peer_role() {
        let group = PeerRecordGroup {
            reported_details: false,
            id: "third_party_endpoint".into(),
            fields: vec![PeerRecordGroup::OBSERVATION_SOURCE.into()],
            meaning: "Project the independently reported observation endpoint".into(),
        };
        let rows = branches(&group);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].field, PeerRecordGroup::OBSERVATION_SOURCE);
        assert_eq!(rows[0].target, PeerRecordGroup::OBSERVATION_TARGET);
        assert!(
            rows.iter()
                .all(|row| row.predicate["source_position"]["code"] == 3)
        );
        assert!(
            rows.iter()
                .all(|row| row.predicate["native_scope"] == "third_party")
        );
    }

    #[test]
    fn peer_export_preserves_roles_and_supported_members() {
        let group = PeerRecordGroup {
            reported_details: false,
            id: "peer_endpoints".into(),
            fields: vec!["src_endpoint".into(), "dst_endpoint".into()],
            meaning: "Project each peer".into(),
        };
        let rows = branches(&group);
        assert_eq!(rows.len(), 16);
        for (slice, field, role) in [
            (&rows[..8], "src_endpoint", "source"),
            (&rows[8..], "dst_endpoint", "destination"),
        ] {
            assert_eq!(slice[0].field, field);
            assert_eq!(slice[0].target, format!("ecspect.target.event.{field}_ref"));
            assert_eq!(slice[1].predicate["details"]["points_to"], role);
            assert_eq!(slice[2].target, format!("{role}.ip"));
            assert_eq!(slice[4].target, format!("{role}.domain"));
            assert_eq!(slice[6].target, format!("{role}.port"));
            assert!(
                slice
                    .iter()
                    .all(|row| row.predicate["native_scope"] == role)
            );
        }
    }
}
