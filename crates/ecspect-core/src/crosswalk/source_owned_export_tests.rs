use super::*;

#[test]
fn source_owned_export_covers_exact_paths_roles_constraints_and_numeric_conditions()
-> Result<(), Error> {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/attack-export/declaration.json"
    ))?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/attack-export/source-reference.json"
    ))?;
    let group: crate::conversion::SourceOwnedGroup =
        serde_json::from_value(fixture["source_owned_groups"][0].clone())?;
    let branches = source_owned_export::branches(&group, &source, "email_activity")?;
    let expected = include_str!("../../../../fixtures/conversion/attack-export/expected-pairs.csv")
        .lines()
        .skip(1)
        .map(|line| {
            line.trim_end_matches('\r')
                .split(',')
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect::<BTreeSet<_>>();
    let got = branches
        .iter()
        .map(|b| vec![b.field.clone(), b.target.clone(), b.role.to_owned()])
        .collect::<BTreeSet<_>>();
    assert_eq!(branches.len(), 59);
    assert_eq!(got.len(), branches.len());
    assert_eq!(got, expected);
    for branch in &branches {
        let attribute = json!({"type":"string_t","requirement":"optional"});
        let metadata = source_owned_export::metadata(&group, branch, &attribute)?;
        assert_eq!(metadata["equal_records"], "preserved");
        assert_eq!(metadata["existing_pool_indices"], "preserved");
        assert_eq!(metadata["complete_source_conversion"], false);
        assert_eq!(metadata["source_absent"], "leave_context_and_report_absent");
        assert!(source_owned_export::metadata(&group, branch, &Value::Null).is_err());
        if branch.field.ends_with(".uid_numeric") {
            let parent = branch
                .field
                .strip_suffix("uid_numeric")
                .ok_or_else(|| invalid("numeric source path"))?;
            assert_eq!(
                metadata["source_predicate"]["requires_source_fields"],
                json!([format!("{parent}uid")])
            );
            assert_eq!(
                metadata["source_predicate"]["numeric_domain"]["max"],
                "9223372036854775807"
            );
            assert_eq!(metadata["source_predicate"]["inferred_values"], false);
        }
        if branch.field.starts_with("attacks.sub_technique.") {
            let ancestors = metadata["source_predicate"]["source_ancestors"]
                .as_array()
                .ok_or_else(|| invalid("ancestor fixture"))?;
            assert_eq!(
                ancestors.last().map(|v| &v["object"]),
                Some(&json!("sub_technique"))
            );
        }
    }
    let deprecated = branches
        .iter()
        .find(|b| b.field == "attacks.tactics" && source_owned_export::is_container(b.role))
        .ok_or_else(|| invalid("deprecated array branch"))?;
    assert_eq!(
        deprecated.predicate["source_ancestors"][0]["constraints"]["at_least_one"],
        json!(["tactic", "technique", "sub_technique"])
    );
    assert_eq!(deprecated.predicate["source_ancestors"][1]["array"], true);
    assert!(source_owned_export::branches(&group, &json!({}), "email_activity").is_err());
    Ok(())
}

#[test]
fn nested_attack_exports_preserve_paths_owner_identity_and_parent_conditions() -> Result<(), Error>
{
    let group: crate::conversion::SourceOwnedGroup = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/attack-partitions/declaration-corrected.json"
    ))?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/attack-partitions/reference.json"
    ))?;
    let branches = source_owned_export::branches(&group, &source, "detection_finding")?;
    // Four independent owners of the same 59 field/role pairs. Identity witnesses
    // are conditions; they must not acquire extra conversion rows.
    assert_eq!(branches.len(), 236);
    let expected = include_str!("../../../../fixtures/conversion/attack-export/expected-pairs.csv")
        .lines()
        .skip(1)
        .map(|line| {
            line.trim_end_matches('\r')
                .split(',')
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    for (prefix, reference, binding, id) in [
        (
            "attacks",
            "ecspect.target.event.attack_refs",
            "event_attack_occurrences",
            None,
        ),
        (
            "finding_info.attacks",
            "ecspect.target.finding.attack_refs",
            "finding_attack_occurrences",
            Some("finding_owners"),
        ),
        (
            "osint.attacks",
            "threat.indicator.ecspect.indicator.attack_refs",
            "indicator_attack_occurrences",
            Some("indicators_owners"),
        ),
        (
            "finding_info.related_events.attacks",
            "event.ecspect.related_event.attack_refs",
            "related_event_attacks",
            Some("related_owners"),
        ),
    ] {
        let selected = branches
            .iter()
            .filter(|b| b.field == prefix || b.field.starts_with(&format!("{prefix}.")))
            .collect::<Vec<_>>();
        assert_eq!(selected.len(), 59, "{prefix}");
        let expected = expected
            .iter()
            .map(|row| {
                vec![
                    row[0].replacen("attacks", prefix, 1),
                    if row[2] == "source_owned_owner_references" {
                        reference.into()
                    } else {
                        row[1].clone()
                    },
                    row[2].clone(),
                ]
            })
            .collect::<BTreeSet<_>>();
        let got = selected
            .iter()
            .map(|b| vec![b.field.clone(), b.target.clone(), b.role.into()])
            .collect::<BTreeSet<_>>();
        assert_eq!(got, expected);
        for b in selected {
            let m = source_owned_export::metadata(&group, b, &json!({"type":"string_t"}))?;
            assert_eq!(m["owner_binding"], binding);
            assert_eq!(m["owner_reference"], reference);
            assert_eq!(m["complete_source_conversion"], false);
            match id {
                None => assert!(m["source_predicate"].get("owner_partition").is_none()),
                Some(id) => {
                    let p = &m["source_predicate"]["owner_partition"];
                    assert_eq!(p["association_id"], id);
                    assert_eq!(p["identity_inference"], false);
                    assert_eq!(p["source_identity"], "uid");
                    assert_eq!(p["proof_inputs"], "original_source_and_context_bytes");
                    assert_eq!(p["unmatched_native_owners"], "preserved");
                    let a = m["source_predicate"]["source_ancestors"]
                        .as_array()
                        .ok_or_else(|| invalid("ancestry"))?;
                    if prefix.starts_with("osint.") {
                        assert_eq!(a[0]["object"], "osint");
                        assert_eq!(a[0]["array"], true);
                        assert_eq!(p["target_identity_array"], true);
                    }
                    if id == "related_owners" {
                        assert_eq!(a[0]["object"], "finding_info");
                        assert_eq!(a[0]["array"], false);
                        assert_eq!(a[1]["path"], "finding_info.related_events");
                        assert_eq!(a[1]["object"], "related_event");
                        assert_eq!(a[1]["array"], true);
                        assert_eq!(p["parent"]["membership"]["order"], "membership");
                        assert_eq!(
                            p["parent"]["links"][0]["binding"],
                            "related_event_primary_finding"
                        );
                    }
                }
            }
        }
    }
    assert!(source_owned_export::branches(&group, &source, "unknown_class").is_err());
    Ok(())
}

#[test]
fn shared_pool_export_distinguishes_append_from_selected_owner_replay() -> Result<(), Error> {
    let group: crate::conversion::SourceOwnedGroup = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/attack-partitions/declaration-corrected.json"
    ))?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/attack-partitions/reference.json"
    ))?;
    for branch in source_owned_export::branches(&group, &source, "detection_finding")? {
        let metadata = source_owned_export::metadata(&group, &branch, &json!({"type":"string_t"}))?;
        assert_eq!(
            metadata["existing_collection"],
            "preserve_valid_shared_pool"
        );
        assert_eq!(
            metadata["selected_owner_reference_absent"],
            "append_new_distinct_records"
        );
        assert_eq!(
            metadata["selected_owner_reference_present"],
            "verify_exact_projection_in_original_reference_order"
        );
    }
    Ok(())
}
