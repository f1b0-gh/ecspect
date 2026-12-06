use super::*;
use crate::{catalogue::Catalogue, conversion::SourceOwnedGroup, validation::Selection};
use serde_json::json;
use std::path::PathBuf;

fn fixture() -> Result<
    (
        ContextIdentity,
        Value,
        SourceOwnedGroup,
        EcsReference,
        ValidationPlan,
    ),
    Error,
> {
    let declaration: ContextIdentity = serde_json::from_value(json!({
        "source_path":["src_endpoint"], "source_object":"network_endpoint",
        "target_owner":"source", "when_present":["traffic"],
        "witnesses":[{"source_field":"ip","target_field":"ip","comparison":"ip","anchor":true}],
        "meaning":"The observation's source peer must equal the independently supplied native source."
    }))?;
    let records: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/traffic-descriptions/declaration.json"
    ))?;
    let group: SourceOwnedGroup = serde_json::from_value(json!({
        "id":"traffic", "source_field":"traffic", "meaning":"Traffic for this observation.",
        "records":records
    }))?;
    let reference = json!({"classes":{"network_activity":{"uid":4001,"attributes":{
        "src_endpoint":{"type":"object_t","object_type":"network_endpoint"},
        "traffic":{"type":"object_t","object_type":"network_traffic","is_array":false}
    }}},"objects":{"network_endpoint":{"attributes":{
        "ip":{"type":"ip_t","requirement":"optional"}
    }}}});
    let mut complete_reference: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/traffic-descriptions/reference.json"
    ))?;
    complete_reference["classes"] = reference["classes"].clone();
    complete_reference["objects"]["network_endpoint"] =
        reference["objects"]["network_endpoint"].clone();
    let reference = complete_reference;
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/traffic-descriptions");
    let catalogue = Catalogue::load(&root)?;
    let native = ValidationPlan::compile(
        &catalogue,
        &Selection::Record {
            definition: "records/raw".into(),
        },
    )?;
    Ok((declaration, reference, group, EcsReference::load()?, native))
}

#[test]
fn selected_scalar_traffic_group_can_require_original_peer_identity() -> Result<(), Error> {
    let (declaration, reference, group, ecs, native) = fixture()?;
    let plan = Plan::compile(
        &declaration,
        &reference,
        "network_activity",
        &ecs,
        &native,
        &[],
        (&[], std::slice::from_ref(&group), None, &Default::default()),
    )?;
    let source = RawDocument::parse(
        br#"{"class_uid":4001,"traffic":{"bytes":42},"src_endpoint":{"ip":"2001:db8::1"}}"#,
    )?;
    let context = RawDocument::parse(br#"{"source":{"ip":"2001:0db8:0:0:0:0:0:1"}}"#)?;
    assert_eq!(
        plan.verify(&source, &context)
            .map(|v| v.map(|v| v.matched_witnesses.len()))
            .map_err(|e| e.reason),
        Ok(Some(1))
    );
    for (raw, expected) in [
        (
            br#"{"source":{"ip":"2001:db8::2"}}"#.as_slice(),
            IdentityReason::Conflict,
        ),
        (br#"{}"#.as_slice(), IdentityReason::Missing),
        (
            br#"{"source":[{"ip":"2001:db8::1"}]}"#.as_slice(),
            IdentityReason::ContextMalformed,
        ),
    ] {
        let other = RawDocument::parse(raw)?;
        assert_eq!(
            plan.verify(&source, &other)
                .map(|_| ())
                .map_err(|e| e.reason),
            Err(expected)
        );
    }
    let absent = RawDocument::parse(br#"{"class_uid":4001}"#)?;
    assert!(
        plan.verify(&absent, &context)
            .map_err(|e| invalid(format!("{e:?}")))?
            .is_none()
    );
    Ok(())
}

#[test]
fn unselected_array_or_mismatched_object_triggers_remain_forbidden() -> Result<(), Error> {
    let (declaration, reference, group, ecs, native) = fixture()?;
    assert!(
        Plan::compile(
            &declaration,
            &reference,
            "network_activity",
            &ecs,
            &native,
            &[],
            (&[], &[], None, &Default::default())
        )
        .is_err()
    );
    for (key, value) in [
        ("is_array", json!(true)),
        ("is_array", json!("false")),
        ("object_type", json!("different_object")),
        ("type", json!("string_t")),
    ] {
        let mut changed = reference.clone();
        changed["classes"]["network_activity"]["attributes"]["traffic"][key] = value;
        assert!(
            Plan::compile(
                &declaration,
                &changed,
                "network_activity",
                &ecs,
                &native,
                &[],
                (&[], std::slice::from_ref(&group), None, &Default::default())
            )
            .is_err(),
            "{key}"
        );
    }
    for value in [json!(true), json!(null), json!("false")] {
        let mut changed: SourceOwnedGroup = serde_json::from_value(serde_json::to_value(&group)?)?;
        changed.records["source_array"] = value;
        assert!(
            Plan::compile(
                &declaration,
                &reference,
                "network_activity",
                &ecs,
                &native,
                &[],
                (&[], &[changed], None, &Default::default())
            )
            .is_err()
        );
    }
    Ok(())
}

#[test]
fn source_owned_writers_cannot_supply_their_own_identity_evidence() -> Result<(), Error> {
    let (declaration, reference, mut group, ecs, native) = fixture()?;
    // A group owning an ancestor of a witness must be refused as well as a
    // writer of the exact leaf. Equality after construction is not evidence.
    for target in ["source", "source.ip"] {
        group.records["target_collection"] = json!(target);
        let error = Plan::compile(
            &declaration,
            &reference,
            "network_activity",
            &ecs,
            &native,
            &[],
            (&[], std::slice::from_ref(&group), None, &Default::default()),
        )
        .err()
        .ok_or_else(|| invalid("identity accepted overlapping writer"))?;
        assert!(
            error.to_string().contains("identity witness overlaps"),
            "{error}"
        );
    }
    Ok(())
}

#[test]
fn explicitly_selected_additional_scalar_root_can_trigger_identity() -> Result<(), Error> {
    let (mut declaration, mut reference, mut group, ecs, native) = fixture()?;
    declaration.when_present = vec!["traffic_second".into()];
    reference["classes"]["network_activity"]["attributes"]["traffic_second"] =
        reference["classes"]["network_activity"]["attributes"]["traffic"].clone();
    group.roots.push(crate::conversion::SourceOwnedRoot {
        source_field: "traffic_second".into(),
        source_array: false,
        event_reference: "event.ecspect.second_traffic_ref".into(),
        event_binding: "second_traffic".into(),
    });
    assert!(
        Plan::compile(
            &declaration,
            &reference,
            "network_activity",
            &ecs,
            &native,
            &[],
            (&[], std::slice::from_ref(&group), None, &Default::default())
        )
        .is_ok()
    );
    group.roots[0].source_array = true;
    assert!(
        Plan::compile(
            &declaration,
            &reference,
            "network_activity",
            &ecs,
            &native,
            &[],
            (&[], std::slice::from_ref(&group), None, &Default::default())
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn nested_fresh_array_requires_exact_original_owner_identity() -> Result<(), Error> {
    let (mut declaration, mut reference, _, ecs, native) = fixture()?;
    declaration.when_present = vec!["src_endpoint.observations".into()];
    reference["objects"]["network_endpoint"]["attributes"]["observations"] =
        json!({"type":"object_t", "object_type":"network_traffic", "is_array":true});
    let compile = |scope: &(Vec<String>, Vec<String>)| {
        Plan::compile(
            &declaration,
            &reference,
            "network_activity",
            &ecs,
            &native,
            &[],
            (&[], &[], None, scope),
        )
    };
    let sources = vec!["src_endpoint.observations".into()];
    for scope in [
        (vec!["src_endpoint".into()], vec!["event.records".into()]),
        (
            vec!["src_endpoint.other".into()],
            vec!["event.records".into()],
        ),
        (sources.clone(), vec!["source".into()]),
        (sources.clone(), vec!["source.ip".into()]),
    ] {
        assert!(compile(&scope).is_err());
    }
    let plan = compile(&(sources, vec!["event.records".into()]))?;
    let context = RawDocument::parse(br#"{"source":{"ip":"192.0.2.1"}}"#)?;
    let unrelated = RawDocument::parse(br#"{"class_uid":4001,"src_endpoint":{"ip":"192.0.2.2"}}"#)?;
    assert!(
        plan.verify(&unrelated, &context)
            .map_err(|e| invalid(format!("{e:?}")))?
            .is_none()
    );
    let observed = RawDocument::parse(
        br#"{"class_uid":4001,"src_endpoint":{"ip":"192.0.2.2","observations":[]}}"#,
    )?;
    assert_eq!(
        plan.verify(&observed, &context)
            .map(|_| ())
            .map_err(|e| e.reason),
        Err(IdentityReason::Conflict)
    );
    let observed = RawDocument::parse(
        br#"{"class_uid":4001,"src_endpoint":{"ip":"192.0.2.1","observations":[{}]}}"#,
    )?;
    assert_eq!(
        plan.verify(&observed, &context)
            .map(|value| value.map(|v| v.matched_witnesses.len()))
            .map_err(|e| e.reason),
        Ok(Some(1))
    );
    Ok(())
}
