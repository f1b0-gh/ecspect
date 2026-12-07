//! Independent scalar/array ticket correspondence expectations, not generated from exports.
use super::*;
#[test]
fn ticket_exports_cover_both_roots_constants_enums_and_original_reference_policy()
-> Result<(), Error> {
    let group: crate::conversion::SourceOwnedGroup = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/tickets/group.json"
    ))?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/tickets/export-reference.json"
    ))?;
    let branches = source_owned_export::branches(&group, &source, "detection_finding")?;
    let got = branches
        .iter()
        .map(|b| (b.field.clone(), b.target.clone(), b.role.to_owned()))
        .collect::<BTreeSet<_>>();
    let expected =
        include_str!("../../../../fixtures/conversion/tickets/expected-export-pairs.csv")
            .lines()
            .skip(1)
            .map(|s| {
                let fields = s.trim_end_matches('\r').split(',').collect::<Vec<_>>();
                if fields.len() != 3 {
                    return Err(invalid("expected CSV row"));
                }
                Ok((fields[0].into(), fields[1].into(), fields[2].into()))
            })
            .collect::<Result<BTreeSet<_>, Error>>()?;
    assert_eq!(branches.len(), 30);
    assert_eq!(got, expected);
    for branch in &branches {
        let parts = branch.field.split('.').collect::<Vec<_>>();
        let attr = if parts.len() == 1 {
            &source["classes"]["detection_finding"]["attributes"][parts[0]]
        } else {
            &source["objects"]["ticket"]["attributes"][parts[1]]
        };
        let metadata = source_owned_export::metadata(&group, branch, attr)?;
        let array = parts[0] == "tickets";
        assert_eq!(
            metadata["source_predicate"]["source_ancestors"][0]["array"],
            array
        );
        assert_eq!(
            metadata["owner_reference"],
            if array {
                "event.ecspect.finding_context.ticket_refs"
            } else {
                "event.ecspect.finding_context.ticket_ref"
            }
        );
        assert_eq!(
            metadata["selected_owner_reference_present"],
            "verify_exact_projection_in_original_disjoint_canonical_append_order"
        );
        assert_eq!(
            metadata["reference_proof_inputs"],
            "original_context_before_any_root_writes"
        );
        assert_eq!(metadata["equal_records"], "preserved");
        let predicate = &metadata["source_predicate"];
        if branch.role == "source_owned_owner_references" {
            assert_eq!(
                predicate["target_encoding"],
                if array {
                    "ordered_canonical_pointer_array"
                } else {
                    "canonical_pointer"
                }
            );
        }
        if branch.field.ends_with(".status_details") {
            assert_eq!(predicate["source_encoding"], "text_array");
            assert_eq!(predicate["target_encoding"], "ordered_text_array");
            assert_eq!(predicate["transformation"], "copy_exact_source_text_array");
        }
        if branch.role == "source_owned_constant" {
            if branch.target.ends_with(".url.binding") {
                assert_eq!(predicate["constant"], "source_url");
                assert_eq!(predicate["when_source_present"], branch.field);
            } else {
                assert_eq!(predicate["constant"], "foreign_record");
            }
        }
        if matches!(
            branch.role,
            "source_owned_carrier" | "source_owned_reference"
        ) {
            assert_eq!(predicate["url_policy"], "untagged");
        }
        if branch.role == "source_owned_enum_known" {
            assert_eq!(predicate["caption_validation"], "pinned_source_enum");
            assert_eq!(
                predicate["known_values"].as_array().map(Vec::len),
                Some(if branch.field.ends_with("status_id") {
                    8
                } else {
                    2
                })
            );
        }
        if branch.role == "source_owned_enum_unmapped" {
            assert_eq!(predicate["in"], json!([0, 99]));
            assert_eq!(predicate["require_other_label"], true);
        }
        if branch.role == "source_owned_enum_label" {
            assert_eq!(
                predicate["id_absent"],
                "preserve_label_without_inference_subject_to_target_constraints"
            );
        }
    }
    assert!(source_owned_export::branches(&group, &json!({}), "detection_finding").is_err());
    Ok(())
}
