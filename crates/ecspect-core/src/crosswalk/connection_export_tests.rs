//! Independent branch and ownership expectations, authored before this exporter.
use super::*;
fn contract() -> Result<Value, Error> {
    Ok(serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/connection-info/metadata-contract.json"
    ))?)
}
fn source_reference() -> Result<Value, Error> {
    Ok(serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/connection-info/source-enums.json"
    ))?)
}
fn fixture(value: &Value) -> Result<ConnectionRecordGroup, Error> {
    Ok(serde_json::from_value(value["group"].clone())?)
}

#[test]
fn query_evidence_branches_keep_the_nested_owner_and_query_metadata() -> Result<(), Error> {
    let mut group = fixture(&contract()?)?;
    group.records["source_path"] = json!(["query_evidence", "connection_info"]);
    let rows = branches(&group, false)?;
    assert_eq!(rows.len(), 52);
    let owner = rows
        .iter()
        .find(|row| row.role == "evidence_owner")
        .ok_or_else(|| invalid("missing scoped query evidence owner"))?;
    assert_eq!(owner.field, "query_evidence");
    assert_eq!(owner.target, EVIDENCE_OWNER);
    assert_eq!(owner.predicate["sole_child"], "connection_info");
    assert_eq!(owner.predicate["partial_object"], true);
    for (source, target) in [
        ("query_evidence.connection_info", "connection_info_ref"),
        ("query_evidence.query_type_id", "reported_type_id"),
        ("query_evidence.query_type", "reported_type_label"),
    ] {
        let path = format!("{EVIDENCE_OWNER}.{target}");
        assert_eq!(
            rows.iter()
                .filter(|row| row.field == source && row.target == path)
                .count(),
            1
        );
    }
    let link = rows
        .iter()
        .find(|row| row.role == "evidence_link")
        .ok_or_else(|| invalid("missing query evidence connection link"))?;
    let metadata = metadata(
        &group,
        link,
        &json!({"type": "object_t"}),
        &source_reference()?,
        "evidence_info",
        false,
    )?;
    assert_eq!(metadata["binding"]["name"], EVIDENCE_LINK);
    assert_eq!(
        metadata["binding"]["target"],
        "ecspect.target.connection_observation"
    );
    assert_eq!(metadata["source_association"]["query_type_id"], 7);
    assert!(metadata.get("endpoint_identity").is_none());
    group.records["source_path"] = json!(["query_evidence.connection_info"]);
    assert!(branches(&group, false).is_err());
    Ok(())
}

fn subset(actual: &Value, expected: &Value) {
    if let Some(fields) = expected.as_object() {
        for (key, value) in fields {
            subset(&actual[key], value);
        }
    } else {
        assert_eq!(actual, expected);
    }
}
#[test]
fn connection_branches_cover_every_member_and_distinct_representation() -> Result<(), Error> {
    let expected = contract()?;
    let group = fixture(&expected)?;
    let actual = branches(&group, false)?;
    let rows = expected["rows"]
        .as_array()
        .ok_or_else(|| invalid("test rows missing"))?;
    assert_eq!(actual.len(), 48);
    assert_eq!(rows.len(), actual.len());
    let mut paths = BTreeSet::new();
    for wanted in rows {
        let found = actual
            .iter()
            .filter(|r| {
                wanted["source"].as_str() == Some(r.field.as_str())
                    && wanted["target"].as_str() == Some(r.target.as_str())
                    && wanted["role"].as_str() == Some(r.role)
            })
            .collect::<Vec<_>>();
        assert_eq!(found.len(), 1, "missing/duplicate branch {wanted}");
        let row = found[0];
        subset(&row.predicate, &wanted["predicate"]);
        paths.insert(row.field.as_str());
        let info = metadata(
            &group,
            row,
            &json!({"type":"test_source_type", "requirement":"optional"}),
            &source_reference()?,
            "network_activity",
            false,
        )?;
        subset(&info, &expected["required_metadata"]);
        assert_eq!(info["role"], row.role);
        assert_eq!(info["predicate"], row.predicate);
        assert_eq!(info["source_form"], "scalar");
        assert_eq!(info["source_constraints"]["type"], "test_source_type");
        assert_eq!(info["source_constraints"]["requirement"], "optional");
    }
    assert_eq!(paths.len(), 29);
    Ok(())
}
#[test]
fn connection_references_keep_every_binding_and_owning_occurrence() -> Result<(), Error> {
    let expected = contract()?;
    let group = fixture(&expected)?;
    let rows = branches(&group, false)?;
    let mut names = BTreeSet::new();
    for row in rows.iter().filter(|r| r.role == "reference") {
        let key = row.predicate["reference_key"]
            .as_str()
            .ok_or_else(|| invalid("reference key missing"))?;
        let info = metadata(
            &group,
            row,
            &json!({"requirement":"optional"}),
            &source_reference()?,
            "network_activity",
            false,
        )?;
        assert_eq!(info["binding"]["name"], expected["bindings"][key]);
        assert_eq!(info["binding"]["source"], row.target);
        assert_eq!(info["binding"]["target"], row.predicate["points_to"]);
        assert_eq!(info["binding"]["encoding"], "canonical_json_pointer");
        assert_eq!(info["binding"]["owner"], "new_connection_observation");
        names.insert(key.to_owned());
        if key.starts_with("session.") {
            assert_eq!(info["session_identity"]["owner"], "new_session_entity");
            assert_eq!(
                info["session_identity"]["existing_equal_identifiers"],
                "not_reused"
            );
        }
    }
    assert_eq!(names.len(), 13);
    assert_eq!(
        names,
        expected["bindings"]
            .as_object()
            .ok_or_else(|| invalid("test bindings"))?
            .keys()
            .cloned()
            .collect()
    );
    Ok(())
}
#[test]
fn connection_export_refuses_a_different_source_owner_and_array_shape() -> Result<(), Error> {
    let expected = contract()?;
    let mut group = fixture(&expected)?;
    group.records["source_path"] = json!(["proxy_connection_info"]);
    assert!(branches(&group, false).is_err());
    let group = fixture(&expected)?;
    let sample = RecordProjectionBranch {
        field: "connection_info.session".into(),
        target: "entity.target".into(),
        role: "session_owner",
        predicate: json!({}),
    };
    assert!(
        metadata(
            &group,
            &sample,
            &json!({"is_array":true}),
            &json!({}),
            "network_activity",
            false
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn connection_export_preserves_source_enum_semantics_and_requires_its_reference()
-> Result<(), Error> {
    let group = fixture(&contract()?)?;
    let reference = source_reference()?;
    let rows = branches(&group, false)?;
    for (member, label) in [
        ("boundary_id", "boundary"),
        ("direction_id", "direction"),
        ("protocol_ver_id", "protocol_ver"),
    ] {
        for row in rows.iter().filter(|r| {
            r.field == format!("connection_info.{member}")
                || r.field == format!("connection_info.{label}")
        }) {
            let info = metadata(
                &group,
                row,
                &json!({"requirement":"optional"}),
                &reference,
                "network_activity",
                false,
            )?;
            assert_eq!(
                info["source_enum"],
                reference["objects"]["network_connection_info"]["attributes"][member]["enum"]
            );
            assert_eq!(info["enum_pair"]["id"], format!("connection_info.{member}"));
            assert_eq!(
                info["enum_pair"]["label"],
                format!("connection_info.{label}")
            );
            assert_eq!(info["enum_pair"]["other_requires_nonblank_label"], true);
            assert_eq!(
                info["enum_pair"]["provided_known_label"],
                "must_agree_with_pinned_caption"
            );
            assert!(
                metadata(
                    &group,
                    row,
                    &json!({}),
                    &json!({}),
                    "network_activity",
                    false
                )
                .is_err()
            );
        }
    }
    let row = rows
        .iter()
        .find(|r| r.predicate["reference_key"] == "session.uid_alt_ref")
        .ok_or_else(|| invalid("missing test reference"))?;
    let mut missing = fixture(&contract()?)?;
    missing.records["bindings"]
        .as_object_mut()
        .ok_or_else(|| invalid("bindings missing"))?
        .remove("session.uid_alt_ref");
    assert!(
        metadata(
            &missing,
            row,
            &json!({}),
            &reference,
            "network_activity",
            false
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn proxy_without_a_declared_server_omits_endpoint_identity() -> Result<(), Error> {
    let contract = contract()?;
    let mut proxy = fixture(&contract)?;
    proxy.records["source_path"] = json!(["proxy_connection_info"]);
    proxy.records["network_path"] = json!("ecspect.target.proxy_connection_network");
    proxy.records["target_collection"] = json!("event.ecspect.proxy_connection_observation");
    let branches = branches(&proxy, false)?;
    assert_eq!(branches.len(), 48);
    for branch in &branches {
        let info = metadata(
            &proxy,
            branch,
            &json!({"type":"test_source_type", "requirement":"optional"}),
            &source_reference()?,
            "network_activity",
            false,
        )?;
        assert!(info.get("endpoint_identity").is_none());
    }
    Ok(())
}

#[test]
fn direct_connections_use_source_class_authority_without_endpoint_claims() -> Result<(), Error> {
    let group = fixture(&contract()?)?;
    let branches = branches(&group, false)?;
    let row = branches
        .first()
        .ok_or_else(|| invalid("missing root mapping"))?;
    for class in ["network_connection_query", "network_remediation_activity"] {
        let context = metadata(
            &group,
            row,
            &json!({"requirement":"required"}),
            &source_reference()?,
            class,
            false,
        )?;
        assert_eq!(context["source_association"]["source_class"], class);
        assert_eq!(
            context["source_association"]["source_endpoints_declared"],
            false
        );
        assert_eq!(
            context["source_absent_existing_context"],
            "refused_required_source_object_missing"
        );
        assert!(context.get("endpoint_identity").is_none());
    }
    Ok(())
}
