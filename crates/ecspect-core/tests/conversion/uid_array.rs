//! Per-occurrence UID pairs: explicit associations, exact tokens and atomic refusal.
use super::*;
use ecspect_core::conversion::{AssociationDeclaration, OccurrencePair};
use std::collections::BTreeMap;

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut parent_manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    parent_manifest["entries"].as_array_mut().ok_or_else(||Error::Invalid("entries missing".into()))?.push(json!({
        "id":"objects/source_schema_metadata","kind":"extension_object","module":"source_schema_metadata.ncl"
    }));
    fs::write(
        f.0.join("catalogue/manifest.ncl"),
        nickel(&parent_manifest)?,
    )?;
    fs::write(
        f.0.join("catalogue/source_schema_metadata.ncl"),
        nickel(&json!({
            "name":"source_schema_metadata","instantiated_as":"source_schema","roles":["target"],
            "fields":[{"path":"event.ecspect.source_schema.version","type":"keyword"}]
        }))?,
    )?;

    let fields = json!({"event.ecspect.source_schema":{"cardinality":"scalar","fields":{
        "version":{"cardinality":"scalar"},
        "extensions":{"cardinality":"array","fields":{
            "identifier":{"cardinality":"scalar"},"numeric_identifier":{"cardinality":"scalar"},
            "version":{"cardinality":"scalar"},"label":{"cardinality":"scalar"}
        }}
    }}});
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"source_schema_extensions","instantiated_as":"extensions","within":["source_schema_metadata"],"roles":["target"],
            "fields":[
                    {"path":"event.ecspect.source_schema.extensions.identifier","type":"keyword"},
                {"path":"event.ecspect.source_schema.extensions.numeric_identifier","type":"long"},
                {"path":"event.ecspect.source_schema.extensions.version","type":"keyword"},
                {"path":"event.ecspect.source_schema.extensions.label","type":"keyword"}
            ]
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"schema_test","classes":["authentication","session"],
            "requirements":{"format_version":1,"domain":"identity"},
            "schema":{"format_version":1,"fields":fields}
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({
            "record":"unclassified","schema":{"format_version":1,"fields":fields}
        }))?,
    )?;
    let mut spec = f.spec()?;
    spec["id"] = json!("ocsf.authentication.extensions_uid_pair");
    spec["rules"] = json!([{
        "operation":"object_uid_pair","association_id":"extensions",
        "source_field":"metadata","source_descend":["extensions"],"source_object":"extension",
        "target_path":"event.ecspect.source_schema.extensions.identifier",
        "target_numeric_path":"event.ecspect.source_schema.extensions.numeric_identifier",
        "target_object":"objects/flags",
        "witnesses":[{"source_depth":0,"source_field":"version","target_depth":0,"target_field":"version"}],
        "meaning":"Keep each reported extension UID pair at its explicitly associated occurrence."
    }]);
    Ok((f, spec))
}
fn raw(extensions: Value) -> Value {
    json!({"class_uid":3002,"activity_id":1,"metadata":{"version":"1.9.0","extensions":extensions}})
}
fn base(extensions: Value) -> Value {
    let mut value = context(1);
    value["event"]["ecspect"]["source_schema"] = json!({"version":"1.9.0","extensions":extensions});
    value
}
fn associations(
    source: &[u8],
    context: &[u8],
    indices: &[usize],
) -> BTreeMap<String, AssociationDeclaration> {
    BTreeMap::from([(
        "extensions".into(),
        AssociationDeclaration {
            source_sha256: Sha256::digest(source)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
            context_sha256: Sha256::digest(context)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
            pairs: indices
                .iter()
                .enumerate()
                .map(|(i, j)| OccurrencePair {
                    source: format!("/metadata/extensions/{i}"),
                    target: format!("/event/ecspect/source_schema/extensions/{j}"),
                })
                .collect(),
        },
    )])
}
#[test]
fn uid_arrays_follow_explicit_permutations_and_keep_signed_number_tokens() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let input=br#"{"class_uid":3002,"activity_id":1,"metadata":{"version":"1.9.0","extensions":[{"uid":"000A","uid_numeric":-9223372036854775808,"version":"1"},{"uid":"B","uid_numeric":9007199254740993,"version":"1"}]}}"#;
    let bytes = serde_json::to_vec(&base(
        json!([{"identifier":"B","version":"1"},{"identifier":"000A","version":"1"}]),
    ))?;
    let result =
        plan.project_with_associations(input, &bytes, &associations(input, &bytes, &[1, 0]))?;
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
    assert_eq!(
        serde_json::from_str::<Value>(candidate)?,
        base(json!([
            {"identifier":"B","version":"1","numeric_identifier":9007199254740993i64},
            {"identifier":"000A","version":"1","numeric_identifier":i64::MIN}
        ]))
    );
    assert!(candidate.contains("9007199254740993") && candidate.contains("-9223372036854775808"));
    assert_eq!(result.original, input);
    assert_eq!(result.context, bytes);
    assert!(!result.report.complete_source_conversion);
    assert_eq!(result.report.object_occurrences.len(), 4);
    let replay = plan.project_with_associations(
        input,
        candidate.as_bytes(),
        &associations(input, candidate.as_bytes(), &[1, 0]),
    )?;
    assert_eq!(replay.candidate.as_deref(), Some(candidate));
    Ok(())
}
#[test]
fn uid_arrays_do_not_match_by_position_number_or_unidentified_other_facts() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let input = serde_json::to_vec(&raw(
        json!([{"uid":"A","uid_numeric":-1,"version":"1"},{"uid":"B","uid_numeric":-1,"version":"1"}]),
    ))?;
    for owners in [
        json!([{"identifier":"B","version":"1"},{"identifier":"A","version":"1"}]),
        json!([{"version":"1"},{"identifier":"B","version":"1"}]),
    ] {
        let bytes = serde_json::to_vec(&base(owners))?;
        let result =
            plan.project_with_associations(&input, &bytes, &associations(&input, &bytes, &[0, 1]))?;
        assert!(result.candidate.is_none(), "{:?}", result.report);
        assert_eq!(result.original, input);
        assert_eq!(result.context, bytes);
    }
    Ok(())
}
#[test]
fn uid_arrays_late_invalid_members_or_conflicts_publish_no_partial_pair() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let bytes = serde_json::to_vec(&base(
        json!([{"identifier":"A","version":"1"},{"identifier":"B","version":"1"}]),
    ))?;
    for last in [
        json!({"uid_numeric":3,"version":"1"}),
        json!({"uid":"B","uid_numeric":true,"version":"1"}),
        json!({"uid":"B","uid_numeric":null,"version":"1"}),
        json!({"uid":"B","uid_numeric":1.5,"version":"1"}),
        json!({"uid":"B","uid_numeric":9223372036854775808u64,"version":"1"}),
        json!({"uid":"B","uid_numeric":3}),
        json!({"uid":"B","uid_numeric":3,"version":null}),
    ] {
        let input = serde_json::to_vec(&raw(
            json!([{"uid":"A","uid_numeric":-1,"version":"1"},last]),
        ))?;
        let result =
            plan.project_with_associations(&input, &bytes, &associations(&input, &bytes, &[0, 1]))?;
        assert!(result.candidate.is_none(), "{:?}", result.report);
        assert_eq!(result.original, input);
        assert_eq!(result.context, bytes);
    }
    let input = serde_json::to_vec(&raw(
        json!([{"uid":"A","uid_numeric":-1,"version":"1"},{"uid":"B","uid_numeric":3,"version":"1"}]),
    ))?;
    let conflict = serde_json::to_vec(&base(
        json!([{"identifier":"A","version":"1"},{"identifier":"B","version":"1","numeric_identifier":4}]),
    ))?;
    assert!(
        plan.project_with_associations(
            &input,
            &conflict,
            &associations(&input, &conflict, &[0, 1])
        )?
        .candidate
        .is_none()
    );
    Ok(())
}
#[test]
fn uid_arrays_preserve_optional_absence_empty_arrays_and_reject_wrong_shapes() -> Result<(), Error>
{
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for (source, target, indices) in [
        (raw(json!([])), base(json!([])), vec![]),
        (
            raw(json!([{"name":"only-name","version":"1"}])),
            base(json!([{"label":"independent","version":"1"}])),
            vec![0],
        ),
    ] {
        let input = serde_json::to_vec(&source)?;
        let bytes = serde_json::to_vec(&target)?;
        let result = plan.project_with_associations(
            &input,
            &bytes,
            &associations(&input, &bytes, &indices),
        )?;
        assert_eq!(
            result.candidate.as_deref(),
            std::str::from_utf8(&bytes).ok(),
            "{:?}",
            result.report
        );
    }
    for value in [json!(null), json!({}), json!([null]), json!([4])] {
        let input = serde_json::to_vec(&raw(value))?;
        let bytes = serde_json::to_vec(&base(json!([])))?;
        assert!(
            plan.project_with_associations(&input, &bytes, &associations(&input, &bytes, &[]))?
                .candidate
                .is_none()
        );
    }
    Ok(())
}
#[test]
fn uid_arrays_require_exhaustive_fresh_bijective_associations() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let input = serde_json::to_vec(&raw(
        json!([{"uid":"A","uid_numeric":1,"version":"1"},{"uid":"A","uid_numeric":2,"version":"1"}]),
    ))?;
    let bytes = serde_json::to_vec(&base(
        json!([{"identifier":"A","version":"1"},{"identifier":"A","version":"1"}]),
    ))?;
    assert!(plan.project(&input, &bytes)?.candidate.is_none());
    for indices in [vec![], vec![0], vec![0, 0]] {
        assert!(
            plan.project_with_associations(
                &input,
                &bytes,
                &associations(&input, &bytes, &indices)
            )?
            .candidate
            .is_none()
        );
    }
    let declared = associations(&input, &bytes, &[0, 1]);
    let changed = [bytes.as_slice(), b" "].concat();
    assert!(
        plan.project_with_associations(&input, &changed, &declared)?
            .candidate
            .is_none()
    );
    Ok(())
}
#[test]
fn uid_arrays_reject_mismatched_owners_domains_and_target_validation_failure() -> Result<(), Error>
{
    let (f, spec) = fixture()?;
    f.compile(&spec)?;
    for (key, value) in [
        ("source_object", json!("service")),
        (
            "target_numeric_path",
            json!("event.ecspect.source_schema.extensions.version"),
        ),
        ("target_path", json!("event.ecspect.source_schema.version")),
        ("witnesses", json!([])),
    ] {
        let mut bad = spec.clone();
        bad["rules"][0][key] = value;
        assert!(f.compile(&bad).is_err(), "{key}");
    }
    let path = f.0.join("catalogue/flags.ncl");
    let original = fs::read_to_string(&path)?;
    fs::write(
        path,
        original.replace(
            "\"numeric_identifier\"={\"cardinality\"=\"scalar\"}",
            "\"numeric_identifier\"={\"cardinality\"=\"scalar\",\"minimum\"=0}",
        ),
    )?;
    let plan = f.compile(&spec)?;
    let input = serde_json::to_vec(&raw(json!([{"uid":"A","uid_numeric":-1,"version":"1"}])))?;
    let bytes = serde_json::to_vec(&base(json!([{"identifier":"A","version":"1"}])))?;
    let result =
        plan.project_with_associations(&input, &bytes, &associations(&input, &bytes, &[0]))?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        "target_invalid"
    );
    Ok(())
}

#[path = "uid_reference.rs"]
mod references;
