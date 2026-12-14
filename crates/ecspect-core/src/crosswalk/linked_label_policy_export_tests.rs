use super::*;
#[test]
fn linked_label_policy_metadata_is_explicit_without_changing_strict_defaults() -> Result<(), Error>
{
    let value = json!({"source":"encoding_id","source_label":"encoding","target":"payload_encoding",
        "target_label":"payload_encoding_label","target_unmapped":"payload_encoding_unmapped_code",
        "known_values":[{"source_id":1,"target_value":"base64"}],"require_other_label":true});
    let strict: crate::conversion::AnchoredLinkedEnumeration =
        serde_json::from_value(value.clone())?;
    let mut rows = Vec::new();
    enumeration_branches(&[strict], "packet_list", "event.ecspect.packet", &mut rows);
    assert_eq!(rows.len(), 3);
    for (row, caption) in rows.iter().zip([
        "compiled_source_enum",
        "compiled_source_enum_or_source_specific_other",
        "compiled_source_enum_or_source_specific_other",
    ]) {
        assert_eq!(row.predicate["caption_validation"], caption);
        assert!(row.predicate.get("label_policy").is_none());
        assert!(row.predicate.get("caption_discrepancy").is_none());
    }
    let mut reported = value.clone();
    reported["label_policy"] = json!("preserve_reported");
    let rule: crate::conversion::AnchoredLinkedEnumeration = serde_json::from_value(reported)?;
    let mut rows = Vec::new();
    enumeration_branches(&[rule], "packet_list", "event.ecspect.packet", &mut rows);
    assert_eq!(rows.len(), 3);
    for row in &rows {
        assert_eq!(row.predicate["label_policy"], "preserve_reported");
        assert_eq!(
            row.predicate["caption_validation"],
            "reported_label_retained_code_authoritative_other_label_required_as_declared"
        );
        assert_eq!(
            row.predicate["caption_discrepancy"],
            "enum_label_differs_from_caption"
        );
    }
    assert_eq!(
        rows[2].predicate["id_absent"],
        "preserve_label_without_inference_subject_to_source_and_target_constraints"
    );
    let mut canonical = value;
    canonical["known_caption_as_enum"] = json!(true);
    let rule: crate::conversion::AnchoredLinkedEnumeration = serde_json::from_value(canonical)?;
    let mut rows = Vec::new();
    enumeration_branches(&[rule], "packet_list", "event.ecspect.packet", &mut rows);
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[1].field, "packet_list.encoding");
    assert_eq!(rows[1].target, "event.ecspect.packet.payload_encoding");
    assert_eq!(
        rows[1].predicate["transformation"],
        "verified_caption_to_native_enum"
    );
    assert_eq!(rows[1].predicate["in"], json!([1]));
    assert_eq!(
        rows[3].target,
        "event.ecspect.packet.payload_encoding_label"
    );
    assert_eq!(rows[3].predicate["in"], json!([0, 99]));
    Ok(())
}

#[test]
fn linked_enum_metadata_reads_the_nested_source_owner() -> Result<(), Error> {
    let source = json!({"objects":{
        "remediation":{"attributes":{"kb_article_list":{"description":"Reported KB articles"}}},
        "kb_article":{"attributes":{"os":{"object_type":"os","requirement":"optional"}}},
        "os":{"attributes":{"type_id":{"requirement":"required","enum":{"200":{"caption":"Linux"}}}}}
    }});
    let branch = RecordProjectionBranch {
        field: "remediation.kb_article_list.os.type".into(),
        target: "entity.target.ecspect.kb_article.platform_selector.platform_type_label".into(),
        role: "record_linked_enum_label",
        predicate: json!({
            "paired_id":"remediation.kb_article_list.os.type_id",
            "linked_ancestry":[{
                "source_path":"remediation.kb_article_list","source_parent_object":"remediation",
                "source_record":"kb_article","source_form":"array"
            }]
        }),
    };
    let mut value = json!({});
    metadata(&branch, &source, &mut value)?;
    assert_eq!(value["source_enum"]["200"]["caption"], "Linux");
    assert_eq!(value["member_source_owners"][0]["object"], "os");
    Ok(())
}
