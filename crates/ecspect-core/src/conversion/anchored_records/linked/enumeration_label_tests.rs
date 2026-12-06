use super::*;
use serde_json::json;

#[test]
fn reported_linked_labels_preserve_meaning_and_keep_domain_refusals() -> Result<(), Error> {
    let attrs = json!({
        "encoding_id":{"type":"integer_t","requirement":"optional","sibling":"encoding",
            "enum":{"0":{"caption":"Unknown"},"1":{"caption":"Base64"},"99":{"caption":"Other"}}},
        "encoding":{"type":"string_t","requirement":"optional"}
    });
    let mut rule: AnchoredLinkedEnumeration = serde_json::from_value(json!({
        "source":"encoding_id","source_label":"encoding","target":"payload_encoding",
        "target_label":"payload_encoding_label","target_unmapped":"payload_encoding_unmapped_code",
        "known_values":[{"source_id":1,"target_value":"base64"}],"require_other_label":true
    }))?;
    let prepared = Prepared::compile(&rule, &attrs)?;
    let run = |rule: &AnchoredLinkedEnumeration, input: &str| -> Result<_, Error> {
        let document = RawDocument::parse(input.as_bytes())?;
        let mut values = Map::new();
        let mut pairs = Vec::new();
        let mut budget = BUDGET;
        let status = prepared.build(
            rule,
            document.root(),
            ("/packet_list/2", "/event/ecspect/packet/3"),
            (&mut values, &mut pairs),
            &mut budget,
        );
        Ok((status, values, pairs))
    };
    assert!(matches!(
        run(&rule, r#"{"encoding_id":1,"encoding":"Producer caption"}"#)?.0,
        Err(Refusal::SourceValue)
    ));
    rule.label_policy = EnumerationLabelPolicy::PreserveReported;
    let (status, values, pairs) = run(&rule, r#"{"encoding_id":1,"encoding":"Producer caption"}"#)?;
    assert!(matches!(status, Ok(Some(1))));
    assert_eq!(
        values,
        json!({"payload_encoding":"base64","payload_encoding_label":"Producer caption"})
            .as_object()
            .ok_or_else(|| invalid("expected object"))?
            .clone()
    );
    assert_eq!(pairs[1].source, "/packet_list/2/encoding");
    assert_eq!(
        pairs[1].target,
        "/event/ecspect/packet/3/payload_encoding_label"
    );
    for input in [
        r#"{}"#,
        r#"{"encoding_id":1}"#,
        r#"{"encoding":"Producer caption"}"#,
        r#"{"encoding_id":1,"encoding":"Base64"}"#,
        r#"{"encoding_id":99,"encoding":"vendor format"}"#,
    ] {
        assert!(matches!(run(&rule, input)?.0, Ok(None)), "{input}");
    }
    for input in [
        r#"{"encoding_id":77,"encoding":"Base64"}"#,
        r#"{"encoding_id":99}"#,
        r#"{"encoding_id":99,"encoding":" "}"#,
        r#"{"encoding_id":null}"#,
        r#"{"encoding_id":1.5}"#,
        r#"{"encoding":null}"#,
    ] {
        assert!(
            matches!(run(&rule, input)?.0, Err(Refusal::SourceValue)),
            "{input}"
        );
    }
    rule.known_caption_as_enum = true;
    assert!(rule.check().is_err());
    rule.label_policy = EnumerationLabelPolicy::RequireCaption;
    rule.check()?;
    let (status, values, pairs) = run(&rule, r#"{"encoding_id":1,"encoding":"Base64"}"#)?;
    assert!(matches!(status, Ok(None)));
    assert_eq!(values.len(), 1);
    assert_eq!(values["payload_encoding"], "base64");
    assert_eq!(pairs[1].source, "/packet_list/2/encoding");
    assert_eq!(pairs[1].target, "/event/ecspect/packet/3/payload_encoding");
    for input in [
        r#"{"encoding_id":99,"encoding":"custom payload"}"#,
        r#"{"encoding":"custom payload"}"#,
    ] {
        let (status, values, pairs) = run(&rule, input)?;
        assert!(matches!(status, Ok(None)));
        assert_eq!(values["payload_encoding_label"], "custom payload");
        assert!(pairs.iter().any(|pair| pair.source.ends_with("/encoding")
            && pair.target.ends_with("/payload_encoding_label")));
    }
    assert!(matches!(
        run(&rule, r#"{"encoding_id":1,"encoding":"Wrong caption"}"#)?.0,
        Err(Refusal::SourceValue)
    ));
    let mut required = attrs;
    required["encoding_id"]["requirement"] = json!("required");
    let prepared = Prepared::compile(&rule, &required)?;
    let document = RawDocument::parse(br#"{"encoding":"caption"}"#)?;
    let mut budget = BUDGET;
    assert!(matches!(
        prepared.build(
            &rule,
            document.root(),
            ("/packet_list/0", "/event/ecspect/packet/0"),
            (&mut Map::new(), &mut Vec::new()),
            &mut budget
        ),
        Err(Refusal::SourceValue)
    ));
    Ok(())
}

#[test]
fn linked_native_enum_detail_selects_only_its_declared_target() -> Result<(), Error> {
    let attrs = json!({
        "type_id":{"type":"integer_t","requirement":"required","sibling":"type",
            "enum":{"0":{"caption":"Unknown"},"1":{"caption":"Regular File"},
                    "8":{"caption":"Executable File"},"99":{"caption":"Other"}}},
        "type":{"type":"string_t","requirement":"optional"}
    });
    let rule: AnchoredLinkedEnumeration = serde_json::from_value(json!({
        "source":"type_id","source_label":"type","target":"type",
        "target_label":"ecspect.kind.label","target_unmapped":"ecspect.kind.unmapped_code",
        "known_values":[{"source_id":1,"target_value":"file"}],
        "native_detail":{"target_path":"ecspect.kind.specialization","primary_value":"file",
            "known_values":[{"source_id":8,"target_value":"executable"}]},
        "label_policy":"preserve_reported"
    }))?;
    rule.check()?;
    let prepared = Prepared::compile(&rule, &attrs)?;
    for (id, expected_target, expected_value) in [
        (0, "ecspect.kind.unmapped_code", json!(0)),
        (1, "type", json!("file")),
        (8, "ecspect.kind.specialization", json!("executable")),
        (99, "ecspect.kind.unmapped_code", json!(99)),
    ] {
        let input = serde_json::to_vec(&json!({"type_id":id}))?;
        let source = RawDocument::parse(&input)?;
        let mut values = Map::new();
        let mut pairs = Vec::new();
        let mut budget = BUDGET;
        prepared
            .build(
                &rule,
                source.root(),
                ("/file", "/file/0"),
                (&mut values, &mut pairs),
                &mut budget,
            )
            .map_err(|error| invalid(format!("File kind projection refused: {error:?}")))?;
        let companion = id == 8;
        assert_eq!(values.len(), if companion { 2 } else { 1 });
        if companion {
            assert_eq!(values.get("type"), Some(&json!("file")));
            assert_eq!(pairs[1].target, "/file/0/type");
        }
        assert_eq!(values.get(expected_target), Some(&expected_value));
        assert_eq!(pairs.len(), values.len());
        assert_eq!(
            pairs[0].target,
            format!("/file/0/{}", expected_target.replace('.', "/"))
        );
    }
    Ok(())
}
