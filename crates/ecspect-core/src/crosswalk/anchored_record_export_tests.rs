use super::*;
#[test]
fn anchored_export_retains_parent_pairs_and_identity_conditions() -> Result<(), Error> {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-http-headers/declaration.json"
    ))?;
    let group: AnchoredRecordGroup =
        serde_json::from_value(fixture["anchored_record_groups"][0].clone())?;
    let source = json!({"objects":{
        "email":{"constraints":{"at_least_one":["from","to"]}},
        "http_header":{"attributes":{
            "name":{"type":"string_t","requirement":"required"},
            "value":{"type":"string_t","requirement":"required"}
        }}
    }});
    let branches = anchored_branches(&group);
    assert_eq!(
        branches
            .iter()
            .map(|b| (b.field.as_str(), b.target.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("email.http_headers", "email.ecspect.http_headers"),
            ("email.http_headers.name", "email.ecspect.http_headers.name"),
            (
                "email.http_headers.value",
                "email.ecspect.http_headers.value"
            ),
        ]
    );
    for branch in &branches {
        let collection = branch.role == "record_collection";
        let attribute = if collection {
            json!({"type":"object_t","is_array":true,"requirement":"optional"})
        } else {
            source["objects"]["http_header"]["attributes"][branch
                .field
                .rsplit('.')
                .next()
                .ok_or_else(|| invalid("field missing"))?]
            .clone()
        };
        let context = anchored_metadata(&group, branch, &attribute, &source)?;
        assert_eq!(context["physical_order"], "source_array_order");
        assert_eq!(context["equal_records"], "preserved");
        assert_eq!(context["required_record_members"], json!(["name", "value"]));
        assert_eq!(
            context["source_parent_constraints"],
            json!({"at_least_one":["from","to"]})
        );
        assert_eq!(
            context["source_absent_existing_target"],
            "refused_on_binding_eligible_owners"
        );
        assert_eq!(
            context["binding_applicability"],
            "source_and_target_in_original_context"
        );
        assert_eq!(context["identity_link"]["field"], "message_id");
        assert_eq!(context["complete_source_conversion"], false);
        assert_eq!(context["source_predicate"]["source_array"], collection);
        assert_eq!(
            context["source_predicate"]["required_when_parent_present"],
            !collection
        );
    }
    assert!(anchored_metadata(&group, &branches[0], &Value::Null, &json!({})).is_err());
    Ok(())
}

#[test]
fn classification_export_includes_both_origins_and_all_enum_branches() -> Result<(), Error> {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    let group: AnchoredRecordGroup =
        serde_json::from_value(fixture["anchored_record_groups"][0].clone())?;
    let branches = anchored_branches(&group);
    let got: BTreeSet<_> = branches
        .iter()
        .map(|b| (b.field.clone(), b.target.clone()))
        .collect();
    let mut expected = BTreeSet::new();
    for (source, reference) in [
        ("email.data_classification", "single_ref"),
        ("email.data_classifications", "list_refs"),
    ] {
        expected.insert((source.to_owned(), "email.ecspect.classification".to_owned()));
        expected.insert((
            source.to_owned(),
            format!("email.ecspect.classification_sources.{reference}"),
        ));
        expected.insert((
            format!("{source}.uid"),
            "email.ecspect.classification.job_uid".to_owned(),
        ));
        for (member, target) in [
            ("classifier_details.name", "classifier_name"),
            ("classifier_details.type", "classifier_type"),
            ("classifier_details.uid", "classifier_uid"),
            ("status_details", "status_details"),
        ] {
            expected.insert((
                format!("{source}.{member}"),
                format!("email.ecspect.classification.{target}"),
            ));
        }
        for (member, target) in [
            ("size", "classified_size"),
            ("total", "entity_count"),
            ("total", "entity_count_decimal"),
        ] {
            expected.insert((
                format!("{source}.{member}"),
                format!("email.ecspect.classification.{target}"),
            ));
        }
        for (id, label, target) in [
            ("category_id", "category", "data_category"),
            ("confidentiality_id", "confidentiality", "confidentiality"),
            ("status_id", "status", "job_status"),
        ] {
            expected.insert((
                format!("{source}.{id}"),
                format!("email.ecspect.classification.{target}"),
            ));
            expected.insert((
                format!("{source}.{id}"),
                format!("email.ecspect.classification.unmapped.{target}_code"),
            ));
            expected.insert((
                format!("{source}.{label}"),
                format!("email.ecspect.classification.{target}_label"),
            ));
        }
    }
    assert_eq!(branches.len(), 38);
    assert_eq!(got, expected);
    Ok(())
}

#[test]
fn classification_metadata_retains_origins_order_and_pinned_domains() -> Result<(), Error> {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/source-presence.json"
    ))?;
    let group: AnchoredRecordGroup =
        serde_json::from_value(fixture["anchored_record_groups"][0].clone())?;
    let attribute = &source["objects"]["email"]["attributes"]["data_classifications"];
    let branches = anchored_branches(&group);
    let metadata = anchored_metadata(&group, &branches[0], attribute, &source)?;
    assert_eq!(
        metadata["physical_order"],
        "singleton_then_source_array_order"
    );
    assert_eq!(
        metadata["source_singleton"],
        fixture["anchored_record_groups"][0]["source_singleton"]
    );
    assert_eq!(
        metadata["collection_reference"],
        fixture["anchored_record_groups"][0]["collection_reference"]
    );
    assert_eq!(
        metadata["record_enumerations"],
        fixture["anchored_record_groups"][0]["enumerations"]
    );
    assert_eq!(metadata["max_records"], 4096);
    assert_eq!(
        metadata["record_limit_scope"],
        "combined_singleton_and_list"
    );
    assert_eq!(metadata["complete_source_conversion"], false);
    for branch in &branches {
        let parts: Vec<_> = branch.field.split('.').collect();
        let attr = if parts.len() == 2 {
            &source["objects"]["email"]["attributes"][parts[1]]
        } else if parts.len() == 4 {
            &source["objects"]["classifier_details"]["attributes"][parts[3]]
        } else {
            &source["objects"]["data_classification"]["attributes"][parts[2]]
        };
        let context = anchored_metadata(&group, branch, attr, &source)?;
        assert_eq!(context["source_predicate"]["field"], branch.field);
        assert_eq!(
            context["source_form"],
            if parts[1] == "data_classification" {
                "singleton"
            } else {
                "list"
            }
        );
        assert_eq!(
            context["source_form_deprecated"],
            if parts[1] == "data_classification" {
                json!({"message":"Use the attribute <code>data_classifications</code> instead",
                    "since":"1.4.0","superseded_by":["data_classifications"]})
            } else {
                Value::Null
            }
        );
        assert_eq!(
            context["source_parent_constraints"],
            json!({"at_least_one":["from","to"]})
        );
        assert_eq!(
            context["source_predicate"]["declared_source_type"],
            attr["type"]
        );
        match branch.role {
            "record_enum_known" => {
                assert_eq!(context["source_enum"], attr["enum"]);
                assert_eq!(
                    context["source_predicate"]["transformation"],
                    "pinned_finite_mapping"
                );
                assert!(
                    context["source_predicate"]["known_values"]
                        .as_array()
                        .is_some_and(|v| !v.is_empty())
                );
            }
            "record_enum_unmapped" => {
                assert_eq!(context["source_predicate"]["in"], json!([0, 99]));
                assert_eq!(context["source_predicate"]["require_other_label"], true);
            }
            "record_enum_label" => {
                assert!(context["source_predicate"]["paired_id"].as_str().is_some());
                assert!(context["source_enum"].is_object());
            }
            "record_origin_reference" => {
                assert_eq!(
                    context["source_predicate"]["points_to"],
                    "email.ecspect.classification"
                );
                assert_eq!(
                    context["source_predicate"]["reference_binding"],
                    if parts[1] == "data_classification" {
                        "email_classification_source_single_ref"
                    } else {
                        "email_classification_source_list_refs"
                    }
                );
            }
            _ => {}
        }
    }
    let mut broken = source.clone();
    if let Some(attr) =
        broken["objects"]["data_classification"]["attributes"]["category_id"].as_object_mut()
    {
        attr.remove("enum");
    }
    let enum_branch = branches
        .iter()
        .find(|b| b.role == "record_enum_known")
        .ok_or_else(|| invalid("enum branch absent"))?;
    assert!(
        anchored_metadata(
            &group,
            enum_branch,
            &broken["objects"]["data_classification"]["attributes"]["category_id"],
            &broken
        )
        .is_err()
    );

    Ok(())
}

#[test]
fn classification_member_export_retains_child_presence_and_text_array_order() -> Result<(), Error> {
    let mut fixture: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    fixture["anchored_record_groups"][0]["fields"] = json!([
        {"source":"classifier_details.type","target":"classifier_type"},
        {"source":"status_details","target":"status_details","source_encoding":{"kind":"text_array"}}
    ]);
    let group: AnchoredRecordGroup =
        serde_json::from_value(fixture["anchored_record_groups"][0].clone())?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/source-presence.json"
    ))?;
    for branch in anchored_branches(&group)
        .iter()
        .filter(|b| b.role == "record_member")
    {
        let is_status = branch.field.ends_with(".status_details");
        let attr = if is_status {
            &source["objects"]["data_classification"]["attributes"]["status_details"]
        } else {
            &source["objects"]["classifier_details"]["attributes"]["type"]
        };
        let context = anchored_metadata(&group, branch, attr, &source)?;
        if is_status {
            let predicate = &context["source_predicate"];
            assert_eq!(predicate["source_encoding"], "ordered_text_array");
            assert_eq!(predicate["target_encoding"], "ordered_text_array");
            assert_eq!(predicate["physical_order"], "source_array_order");
            assert_eq!(predicate["equal_items"], "preserved");
            assert_eq!(predicate["empty_collection"], "preserved");
            assert_eq!(predicate["max_items"], 4096);
        } else {
            let path = branch
                .field
                .strip_suffix(".type")
                .ok_or_else(|| invalid("field suffix"))?;
            assert_eq!(
                context["member_source_owners"],
                json!([{
                    "path":path,"object":"classifier_details","required_when_parent_present":false,
                    "required_members":["type"],"constraints":null
                }])
            );
            assert_eq!(
                context["source_predicate"]["required_when_parent_present"],
                true
            );
        }
    }
    Ok(())
}

#[test]
fn classification_integer_export_separates_numeric_and_decimal_domains() -> Result<(), Error> {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/source-presence.json"
    ))?;
    let group: AnchoredRecordGroup =
        serde_json::from_value(fixture["anchored_record_groups"][0].clone())?;
    let branches = anchored_branches(&group);
    assert_eq!(branches.len(), 38);
    let integers: Vec<_> = branches
        .iter()
        .filter(|b| b.role.starts_with("record_integer_"))
        .collect();
    assert_eq!(integers.len(), 6);
    for branch in integers {
        let name = branch
            .field
            .rsplit('.')
            .next()
            .ok_or_else(|| invalid("field"))?;
        let attr = &source["objects"]["data_classification"]["attributes"][name];
        let m = anchored_metadata(&group, branch, attr, &source)?;
        assert_eq!(
            m["record_integers"],
            fixture["anchored_record_groups"][0]["integers"]
        );
        let p = &m["source_predicate"];
        assert_eq!(p["fraction"], "refused");
        assert_eq!(p["source_encoding"], "exact_signed_integer");
        assert_eq!(p["unit_conversion"], "none");
        if name == "size" {
            assert_eq!(p["source_domain"], "signed_64_bit");
            assert_eq!(p["out_of_range"], "refused");
            assert_eq!(p["target_encoding"], "exact_reported_number");
        } else {
            assert_eq!(p["source_domain"], "unbounded_integer");
            assert_eq!(p["representations"], "exclusive_numeric_or_decimal");
            assert_eq!(p["max_decimal_bytes"], 32766);
            if branch.role == "record_integer_decimal" {
                assert_eq!(p["when"], "outside_signed_64_bit");
                assert_eq!(p["transformation"], "exact_integer_to_decimal_text");
                assert_eq!(
                    p["alternative_must_be_absent"],
                    "email.ecspect.classification.entity_count"
                );
            } else {
                assert_eq!(p["when"], "fits_signed_64_bit");
                assert_eq!(
                    p["alternative_must_be_absent"],
                    "email.ecspect.classification.entity_count_decimal"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn child_export_retains_nested_ownership_numeric_domains_and_source_forms() -> Result<(), Error> {
    let mut declaration: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    declaration["anchored_record_groups"][0]["children"] = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/children.json"
    ))?;
    let group: AnchoredRecordGroup =
        serde_json::from_value(declaration["anchored_record_groups"][0].clone())?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/children-reference.json"
    ))?;
    let branches = anchored_branches(&group);
    assert_eq!(branches.len(), 116);
    let descendants: Vec<_> = branches
        .iter()
        .filter(|b| b.role.starts_with("record_child_"))
        .collect();
    assert_eq!(descendants.len(), 78);
    let fields: BTreeSet<_> = branches.iter().map(|b| (&b.field, &b.target)).collect();
    assert_eq!(fields.len(), 116);
    let numbers: Vec<_> = descendants
        .iter()
        .filter(|b| b.target.ends_with(".row_number_decimal"))
        .collect();
    assert_eq!(numbers.len(), 4);
    for branch in numbers {
        let metadata = anchored_metadata(
            &group,
            branch,
            &source["objects"]["occurrence_details"]["attributes"]["row_number"],
            &source,
        )?;
        assert_eq!(
            metadata["record_limit_scope"],
            "entire_constructed_record_tree"
        );
        assert_eq!(metadata["child_ancestry"].as_array().map(Vec::len), Some(2));
        assert_eq!(
            metadata["child_ancestry"][1]["source_record"],
            "occurrence_details"
        );
        assert_eq!(
            metadata["child_ancestry"][1]["binding_applicability"],
            "generated_owner_in_completed_candidate"
        );
        assert_eq!(
            metadata["child_ancestry"][1]["source_record_constraints"],
            source["objects"]["occurrence_details"]["constraints"]
        );
        assert_eq!(
            metadata["source_predicate"]["when"],
            "outside_signed_64_bit"
        );
        assert_eq!(metadata["source_predicate"]["max_decimal_bytes"], 32766);
        assert!(metadata["source_predicate"].get("child_ancestry").is_none());
    }
    Ok(())
}

#[test]
fn classification_url_export_pairs_literal_carriers_with_native_references() -> Result<(), Error> {
    let mut declaration: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    declaration["anchored_record_groups"][0]["children"] = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/children.json"
    ))?;
    declaration["anchored_record_groups"][0]["urls"] = json!([{
        "source":"src_url", "reference":"job_url_ref", "binding":"embedded_email_classification_job_url"
    }]);
    let group: AnchoredRecordGroup =
        serde_json::from_value(declaration["anchored_record_groups"][0].clone())?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/children-reference.json"
    ))?;
    let branches = anchored_branches(&group);
    assert_eq!(branches.len(), 120);
    let urls: Vec<_> = branches
        .iter()
        .filter(|b| b.role.starts_with("record_url_"))
        .collect();
    assert_eq!(urls.len(), 4);
    let pairs: BTreeSet<_> = urls
        .iter()
        .map(|b| (b.field.as_str(), b.target.as_str()))
        .collect();
    assert_eq!(
        pairs,
        BTreeSet::from([
            ("email.data_classification.src_url", "url.original"),
            ("email.data_classifications.src_url", "url.original"),
            (
                "email.data_classification.src_url",
                "email.ecspect.classification.job_url_ref"
            ),
            (
                "email.data_classifications.src_url",
                "email.ecspect.classification.job_url_ref"
            ),
        ])
    );
    for branch in urls {
        let context = anchored_metadata(
            &group,
            branch,
            &source["objects"]["data_classification"]["attributes"]["src_url"],
            &source,
        )?;
        assert_eq!(
            context["record_urls"],
            declaration["anchored_record_groups"][0]["urls"]
        );
        assert_eq!(
            context["url_pool"]["existing_scalar"],
            "reuse_equal_or_refuse_relocation"
        );
        assert_eq!(
            context["url_pool"]["new_role"]["value"],
            "observed_original_url"
        );
        assert_eq!(
            context["url_pool"]["binding_applicability"],
            "completed_candidate"
        );
        assert_eq!(context["source_predicate"]["lexical_validation"], "none");
        if branch.role == "record_url_reference" {
            assert_eq!(
                context["source_predicate"]["reference_binding"],
                "embedded_email_classification_job_url"
            );
            assert_eq!(context["source_predicate"]["points_to"], "url.original");
            assert_eq!(
                context["source_predicate"]["target_encoding"],
                "canonical_pointer"
            );
        }
    }
    Ok(())
}

fn linked_export_setup() -> Result<(AnchoredRecordGroup, Value), Error> {
    let declaration: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    let linked: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/linked-declarations.json"
    ))?;
    let children: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/children.json"
    ))?;
    let mut group = declaration["anchored_record_groups"][0].clone();
    group["linked_records"] = json!([linked["policy"]]);
    group["linked_records"][0]["fields"][0]["source"] = json!("settings.name");
    group["children"] = children;
    group["children"][0]["linked_records"] = json!([linked["rule"]]);
    group["children"][0]["source_singleton"] = json!({
        "field":"discovery",
        "reference":{"field":"discovery_ref","binding":"test_discovery_ref"}
    });
    let mut source: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/email-classification/children-reference.json"
    ))?;
    source["classes"]["email_activity"]["attributes"]["email"] =
        json!({"type":"object_t","object_type":"email"});
    let mut discovery =
        source["objects"]["data_classification"]["attributes"]["discovery_details"].clone();
    discovery["is_array"] = json!(false);
    source["objects"]["data_classification"]["attributes"]["discovery"] = discovery;
    source["objects"]["policy"]["attributes"] = json!({
        "group":{"type":"object_t","object_type":"group","description":"The policy's group."},
        "settings":{"type":"object_t","object_type":"settings","description":"Policy settings."},
        "data":{"type":"json_t","description":"The exact data of the policy."},
        "is_applied":{"type":"boolean_t","description":"Whether the policy is applied."},
        "uid_numeric":{"type":"long_t","description":"The numeric producer UID."}
    });
    source["objects"]["settings"]["attributes"] = json!({
        "name":{"type":"string_t","description":"The name in policy settings."}
    });
    source["objects"]["group"]["attributes"] = json!({
        "uid":{"type":"string_t","description":"Group producer UID."},
        "uid_alt":{"type":"string_t","description":"Alternate group UID."},
        "uid_numeric":{"type":"long_t","description":"Numeric group UID."},
        "privileges":{"type":"string_t","is_array":true,"description":"Reported privileges."}
    });
    source["objects"]["rule"]["attributes"] = json!({
        "uid":{"type":"string_t","description":"Rule producer UID."},
        "uid_numeric":{"type":"long_t","description":"Numeric rule UID."}
    });
    Ok((serde_json::from_value(group)?, source))
}

fn linked_export_context(
    group: &AnchoredRecordGroup,
    source: &Value,
    path: &str,
    target: &str,
    role: &str,
) -> Result<Value, Error> {
    let branches = anchored_branches(group);
    let branch = branches
        .iter()
        .find(|b| b.field == path && b.target == target && b.role == role)
        .ok_or_else(|| invalid(format!("linked export omits {role} {path} to {target}")))?;
    let resolved =
        resolve_source(source, &format!("class:email_activity.{path}")).map_err(invalid)?;
    let attribute = resolved_attribute(source, &resolved)?;
    let mut metadata = anchored_metadata(group, branch, attribute, source)?;
    metadata["test_source_resolution"] = resolved;
    Ok(metadata)
}

#[test]
fn linked_export_retains_recursive_policy_owner_and_native_link_endpoints() -> Result<(), Error> {
    let (group, source) = linked_export_setup()?;
    for (alias, form) in [
        ("data_classification", "singleton"),
        ("data_classifications", "list"),
    ] {
        let path = format!("email.{alias}.policy.group");
        let object =
            linked_export_context(&group, &source, &path, "group", "record_linked_object")?;
        assert_eq!(object["source_form"], form);
        let chain = &object["linked_ancestry"];
        assert_eq!(chain.as_array().map(Vec::len), Some(2));
        assert_eq!(chain[0]["source_parent_object"], "data_classification");
        assert_eq!(chain[0]["source_path"], format!("email.{alias}.policy"));
        assert_eq!(chain[1]["source_parent_object"], "policy");
        assert_eq!(chain[1]["source_path"], path);
        assert_eq!(chain[1]["source_form"], "singleton");
        assert_eq!(
            chain[1]["scope"],
            json!({"field":"group.ecspect.context.role","value":"policy_group","origin":"conversion_constant"})
        );
        assert_eq!(
            object["test_source_resolution"]["canonical"],
            "objects.policy.attributes.group"
        );
        let association = linked_export_context(
            &group,
            &source,
            &path,
            "ecspect.target.classification_policy_group_link",
            "record_linked_association",
        )?;
        assert_eq!(
            association["linked_ancestry"][1]["binding"],
            json!({"table":"ecspect.target.classification_policy_group_link",
                "owner_endpoint":{"field":"policy_ref","pool":"entity.target"},
                "target_endpoint":{"field":"group_ref","pool":"group"}})
        );
        assert_eq!(
            association["linked_record"]["replay"],
            "valid_original_link_only"
        );
        assert_eq!(
            association["linked_record"]["equal_unlinked_occurrences"],
            "separate_native_records"
        );
        assert_eq!(
            association["linked_record"]["repeated_owner_without_original_link"],
            "refused_as_ambiguous"
        );
        assert_eq!(
            association["linked_record"]["missing_role"],
            "add_if_absent"
        );
        assert_eq!(association["atomic_refusal"], true);
    }
    Ok(())
}

#[test]
fn linked_export_preserves_each_child_alias_and_dotted_member_owner() -> Result<(), Error> {
    let (group, source) = linked_export_setup()?;
    for (alias, form, arrays) in [
        (
            "discovery_details",
            "list",
            json!([
                "email.data_classifications",
                "email.data_classifications.discovery_details"
            ]),
        ),
        (
            "discovery",
            "singleton",
            json!(["email.data_classifications"]),
        ),
    ] {
        let path = format!("email.data_classifications.{alias}.rule");
        let context =
            linked_export_context(&group, &source, &path, "rule", "record_linked_object")?;
        assert_eq!(context["child_ancestry"][0]["source_form"], form);
        assert_eq!(
            context["linked_ancestry"][0]["source_parent_object"],
            "discovery_details"
        );
        assert_eq!(
            context["linked_ancestry"][0]["source_parent"],
            format!("email.data_classifications.{alias}")
        );
        assert_eq!(
            context["linked_ancestry"][0]["target_owner"],
            "email.ecspect.classification.discoveries"
        );
        assert_eq!(context["test_source_resolution"]["arrays"], arrays);
    }
    let context = linked_export_context(
        &group,
        &source,
        "email.data_classification.policy.settings.name",
        "entity.target.name",
        "record_linked_member",
    )?;
    assert_eq!(
        context["test_source_resolution"]["canonical"],
        "objects.settings.attributes.name"
    );
    assert_eq!(context["member_source_owners"][0]["object"], "settings");
    assert_eq!(
        context["member_source_owners"][0]["path"],
        "email.data_classification.policy.settings"
    );
    Ok(())
}

#[test]
fn linked_export_distinguishes_tuple_slots_and_exact_raw_long() -> Result<(), Error> {
    let (group, source) = linked_export_setup()?;
    let parent = "email.data_classifications.policy.group";
    for (field, expected) in [
        (
            "uid",
            vec![
                ("producer", 0),
                ("producer_alternate", 0),
                ("producer_numeric", 0),
                ("producer_alternate_numeric", 0),
            ],
        ),
        (
            "uid_alt",
            vec![
                ("alternate", 0),
                ("producer_alternate", 1),
                ("producer_alternate_numeric", 1),
            ],
        ),
        (
            "uid_numeric",
            vec![("producer_numeric", 1), ("producer_alternate_numeric", 2)],
        ),
    ] {
        let context = linked_export_context(
            &group,
            &source,
            &format!("{parent}.{field}"),
            "group.id",
            "record_linked_identity",
        )?;
        let predicate = &context["source_predicate"];
        let cases = predicate["identity_cases"]
            .as_array()
            .ok_or_else(|| invalid("tuple cases missing"))?;
        assert_eq!(
            cases
                .iter()
                .map(|case| (&case["tag"], &case["position"]))
                .collect::<Vec<_>>(),
            expected
                .iter()
                .map(|(tag, position)| (json!(tag), json!(position)))
                .collect::<Vec<_>>()
                .iter()
                .map(|(tag, position)| (tag, position))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            context["linked_identity"]["layout_field"],
            "group.ecspect.identity.layout"
        );
        if field == "uid_numeric" {
            assert_eq!(predicate["source_encoding"], "signed64_exact_integer");
            assert_eq!(predicate["requires_source"], format!("{parent}.uid"));
            assert_eq!(cases[0]["slot_encoding"], "signed_decimal_text");
            assert_eq!(
                cases[0]["required_sources"],
                json!([format!("{parent}.uid"), format!("{parent}.uid_numeric")])
            );
            assert_eq!(
                cases[0]["absent_sources"],
                json!([format!("{parent}.uid_alt")])
            );
        }
    }
    let parent = "email.data_classifications.discovery_details.rule";
    let context = linked_export_context(
        &group,
        &source,
        &format!("{parent}.uid"),
        "rule.id",
        "record_linked_identity",
    )?;
    let scalar = &context["source_predicate"]["identity_cases"][0];
    assert_eq!(scalar["target_encoding"], "scalar_text");
    assert_eq!(scalar["tag"], Value::Null);
    assert_eq!(scalar["position"], Value::Null);
    assert_eq!(
        scalar["absent_sources"],
        json!([format!("{parent}.uid_numeric")])
    );
    let context = linked_export_context(
        &group,
        &source,
        "email.data_classification.policy.uid_numeric",
        "entity.target.raw.uid_numeric",
        "record_linked_identity",
    )?;
    assert_eq!(context["source_predicate"]["target_encoding"], "raw_long");
    assert_eq!(
        context["source_predicate"]["requires_source"],
        "email.data_classification.policy.uid"
    );
    assert_eq!(
        context["source_predicate"]["transformation"],
        "copy_exact_signed64_token"
    );
    Ok(())
}

#[test]
fn linked_export_describes_array_presence_boolean_and_opaque_policy_data() -> Result<(), Error> {
    let (group, source) = linked_export_setup()?;
    let parent = "email.data_classification.policy";
    let context = linked_export_context(
        &group,
        &source,
        &format!("{parent}.group.privileges"),
        "group.ecspect.group.privileges",
        "record_linked_member",
    )?;
    let predicate = &context["source_predicate"];
    assert_eq!(predicate["empty_collection"], "preserved");
    assert_eq!(predicate["missing"], "absent_unless_required");
    assert_eq!(predicate["physical_order"], "source_array_order");
    assert_eq!(predicate["equal_items"], "preserved");
    let context = linked_export_context(
        &group,
        &source,
        &format!("{parent}.group.privileges"),
        "group.ecspect.group.privilege_layout",
        "record_linked_presence_constant",
    )?;
    let predicate = &context["source_predicate"];
    assert_eq!(predicate["constant"], "reported");
    assert_eq!(
        predicate["when_present"],
        format!("{parent}.group.privileges")
    );
    assert_eq!(predicate["missing"], "absent");
    assert_eq!(predicate["null"], "refused");
    let context = linked_export_context(
        &group,
        &source,
        &format!("{parent}.data"),
        "entity.target.ecspect.policy.data_json",
        "record_linked_member",
    )?;
    let predicate = &context["source_predicate"];
    assert_eq!(predicate["target_encoding"], "opaque_json_text");
    assert_eq!(predicate["max_bytes"], 65536);
    assert_eq!(predicate["number_tokens"], "preserved");
    assert_eq!(predicate["literal_keys"], "preserved");
    assert_eq!(predicate["null"], "encoded_as_json_text");
    assert_eq!(predicate["payload_normalization"], "not_certified");
    let context = linked_export_context(
        &group,
        &source,
        &format!("{parent}.is_applied"),
        "entity.target.ecspect.policy.is_applied",
        "record_linked_member",
    )?;
    assert_eq!(
        context["source_predicate"]["transformation"],
        "copy_boolean"
    );
    assert_eq!(context["source_predicate"]["values"], json!([false, true]));
    Ok(())
}

#[test]
fn linked_export_presence_constant_distinguishes_json_null_from_absence() -> Result<(), Error> {
    let (mut group, source) = linked_export_setup()?;
    group.linked_records[0]
        .presence_constants
        .push(crate::conversion::AnchoredLinkedConstant {
            source: "data".into(),
            target: "ecspect.policy.data_presence".into(),
            value: "reported".into(),
        });
    let path = "email.data_classification.policy.data";
    let context = linked_export_context(
        &group,
        &source,
        path,
        "entity.target.ecspect.policy.data_presence",
        "record_linked_presence_constant",
    )?;
    let predicate = &context["source_predicate"];
    assert_eq!(predicate["constant"], "reported");
    assert_eq!(predicate["when_present"], path);
    assert_eq!(predicate["missing"], "absent");
    assert_eq!(predicate["null"], "triggers_constant");
    Ok(())
}

#[test]
fn linked_export_refuses_missing_meaning_in_the_singleton_owner_chain() -> Result<(), Error> {
    let (group, mut source) = linked_export_setup()?;
    let path = "email.data_classification.policy.group.uid";
    let branches = anchored_branches(&group);
    let branch = branches
        .iter()
        .find(|b| b.field == path && b.target == "group.id")
        .ok_or_else(|| invalid("linked export omits group producer UID"))?;
    source["objects"]["policy"]["attributes"]["group"]["description"] = json!(" ");
    let attr = &source["objects"]["group"]["attributes"]["uid"];
    let error = anchored_metadata(&group, branch, attr, &source)
        .err()
        .ok_or_else(|| invalid("linked export accepted missing source meaning"))?;
    assert!(error.to_string().contains("linked source meaning missing"));
    Ok(())
}
