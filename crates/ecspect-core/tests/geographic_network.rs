//! Maintained network geography: independently authored routes and source facts.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair, OcsfRelease},
    raw_document::RawDocument,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};

fn context(activity: u64, action: &str) -> Value {
    let mut value = json!({"@timestamp":"2026-11-25T12:00:00Z",
        "event":{"kind":"event","dataset":"qualification.geographic.network"},
        "network":{"protocol":"independently-observed-protocol"},
        "source":{"ip":"192.0.2.1","address":"192.0.2.1","geo":{}},
        "destination":{"ip":"192.0.2.2","address":"192.0.2.2","geo":{}}});
    if matches!(activity, 0 | 99) {
        value["ecspect"]["normalization"]["unmapped"] = json!([{"source_field":"activity_id",
            "reason":if activity==0 {"unknown_value"} else {"unsupported"}}]);
    } else {
        value["ecspect"] = json!({"class":"network","activity":action});
        value["event"]["category"] = json!(["network"]);
    }
    value
}
fn associations(source: &[u8], context: &[u8]) -> BTreeMap<String, AssociationDeclaration> {
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    [("source", "src_endpoint"), ("destination", "dst_endpoint")]
        .into_iter()
        .map(|(target, input)| {
            (
                format!("{target}_geo"),
                AssociationDeclaration {
                    source_sha256: hash(source),
                    context_sha256: hash(context),
                    pairs: vec![OccurrencePair {
                        source: format!("/{input}/location"),
                        target: format!("/{target}/geo"),
                    }],
                },
            )
        })
        .collect()
}
fn source(activity: u64, location: &str) -> String {
    format!(
        r#"{{"class_uid":4001,"activity_id":{activity},"src_endpoint":{{"ip":"192.0.2.1","location":{{"country":"FR",{location}}}}},"dst_endpoint":{{"ip":"192.0.2.2","location":{{"country":"GB","long":-0.1}}}},"opaque":9007199254740993}}"#
    )
}

#[test]
fn maintained_network_geographic_routes_exact_axes_and_owner_refusals() -> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_GEOGRAPHIC_NETWORK_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.network_activity.geographic_coordinates",
    )?;
    for (activity, action) in [
        (0, ""),
        (1, "connection_open"),
        (2, "connection_close"),
        (3, "connection_reset"),
        (4, "connection_fail"),
        (5, "connection_refuse"),
        (6, "traffic"),
        (7, "listen"),
        (99, ""),
    ] {
        for (location, full, lat) in [
            (r#""coordinates":[2,48]"#, Some(("2", "48")), None),
            (
                r#""lat":48.000000000000001,"long":2"#,
                Some(("2", "48.000000000000001")),
                None,
            ),
            (r#""lat":48"#, None, Some("48")),
        ] {
            let source = source(activity, location);
            let ctx = serde_json::to_vec(&context(activity, action))?;
            let result = plan.project_with_associations(
                source.as_bytes(),
                &ctx,
                &associations(source.as_bytes(), &ctx),
            )?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
            let raw = RawDocument::parse(candidate.as_bytes())?;
            let geo = raw
                .root()
                .get("source")
                .and_then(|n| n.get("geo"))
                .ok_or_else(|| Error::Invalid("source geo".into()))?;
            assert_eq!(
                geo.get("location")
                    .and_then(|n| Some((n.at(0)?.number_token()?, n.at(1)?.number_token()?))),
                full
            );
            let value: Value = serde_json::from_str(candidate)?;
            assert_eq!(
                value
                    .pointer("/source/geo/ecspect/partial_coordinates/latitude")
                    .and_then(Value::as_str),
                lat
            );
            assert_eq!(
                value.pointer("/destination/geo/ecspect/partial_coordinates/longitude"),
                Some(&json!("-0.1"))
            );
            assert!(!result.report.complete_source_conversion);
            assert_eq!(result.original, source.as_bytes());
            assert_eq!(result.context, ctx);
            let replay = plan.project_with_associations(
                source.as_bytes(),
                candidate.as_bytes(),
                &associations(source.as_bytes(), candidate.as_bytes()),
            )?;
            assert_eq!(replay.candidate.as_deref(), Some(candidate));
        }
        let source = source(activity, r#""lat":48,"long":2"#);
        for changed in [
            json!({"ip":"192.0.2.1","address":"different","geo":{}}),
            json!({"ip":"192.0.2.1","geo":{}}),
        ] {
            let mut ctx = context(activity, action);
            ctx["source"] = changed;
            let ctx = serde_json::to_vec(&ctx)?;
            let result = plan.project_with_associations(
                source.as_bytes(),
                &ctx,
                &associations(source.as_bytes(), &ctx),
            )?;
            assert!(result.candidate.is_none());
            assert_eq!(result.context, ctx);
        }
        let mut ctx = context(activity, action);
        ctx["destination"]["geo"]["location"] = json!([0, 0]);
        let ctx = serde_json::to_vec(&ctx)?;
        let result = plan.project_with_associations(
            source.as_bytes(),
            &ctx,
            &associations(source.as_bytes(), &ctx),
        )?;
        assert!(
            result.candidate.is_none(),
            "late destination conflict must discard source projection"
        );
        assert_eq!(result.context, ctx);
    }
    // Real binding boundaries: absence must not synthesize a location, and
    // association declarations cannot swap independently identified endpoints.
    let raw = source(1, r#""lat":48,"long":2"#);
    let mut absent: Value = serde_json::from_str(&raw)?;
    absent["src_endpoint"]["location"] = json!({"country":"FR"});
    let absent = serde_json::to_vec(&absent)?;
    let ctx = serde_json::to_vec(&context(1, "connection_open"))?;
    let result = plan.project_with_associations(&absent, &ctx, &associations(&absent, &ctx))?;
    let candidate = result.candidate.as_deref().ok_or_else(|| {
        Error::Invalid(format!("coordinate absence refused: {:?}", result.report))
    })?;
    let value: Value = serde_json::from_str(candidate)?;
    assert_eq!(value.pointer("/source/geo"), Some(&json!({})));
    assert_eq!(
        value.pointer("/destination/geo/ecspect/partial_coordinates/longitude"),
        Some(&json!("-0.1"))
    );

    let mut no_locations: Value = serde_json::from_str(&raw)?;
    no_locations["src_endpoint"] = json!({"ip":"192.0.2.1"});
    no_locations["dst_endpoint"] = json!({"ip":"192.0.2.2"});
    let no_locations = serde_json::to_vec(&no_locations)?;
    let result = plan.project_with_associations(&no_locations, &ctx, &BTreeMap::new())?;
    assert!(
        result.candidate.is_none(),
        "missing declarations must refuse even when source locations are absent"
    );
    let mut empty_pairs = associations(&no_locations, &ctx);
    for declaration in empty_pairs.values_mut() {
        declaration.pairs.clear();
    }
    let result = plan.project_with_associations(&no_locations, &ctx, &empty_pairs)?;
    assert!(
        result.candidate.is_none(),
        "unpaired target objects must refuse"
    );
    let mut empty_context = context(1, "connection_open");
    empty_context["source"] = json!({"ip":"192.0.2.1","address":"192.0.2.1"});
    empty_context["destination"] = json!({"ip":"192.0.2.2","address":"192.0.2.2"});
    let empty_context = serde_json::to_vec(&empty_context)?;
    let mut empty_pairs = associations(&no_locations, &empty_context);
    for declaration in empty_pairs.values_mut() {
        declaration.pairs.clear();
    }
    let result = plan.project_with_associations(&no_locations, &empty_context, &empty_pairs)?;
    let candidate = result.candidate.as_deref().ok_or_else(|| {
        Error::Invalid(format!(
            "explicitly declared location absence refused: {:?}",
            result.report
        ))
    })?;
    let value: Value = serde_json::from_str(candidate)?;
    assert_eq!(value.pointer("/source/geo"), None);
    assert_eq!(value.pointer("/destination/geo"), None);

    let mut swapped = associations(raw.as_bytes(), &ctx);
    for (name, target) in [
        ("source_geo", "/destination/geo"),
        ("destination_geo", "/source/geo"),
    ] {
        let declared = swapped
            .get_mut(name)
            .ok_or_else(|| Error::Invalid("missing test association".into()))?;
        declared.pairs[0].target = target.into();
    }
    let result = plan.project_with_associations(raw.as_bytes(), &ctx, &swapped)?;
    assert!(
        result.candidate.is_none(),
        "swapped endpoint roles must refuse"
    );
    assert_eq!(result.context, ctx);

    let mut missing_ip: Value = serde_json::from_str(&raw)?;
    missing_ip["src_endpoint"] = json!({"location":{"country":"FR","lat":48,"long":2}});
    let missing_ip = serde_json::to_vec(&missing_ip)?;
    let result =
        plan.project_with_associations(&missing_ip, &ctx, &associations(&missing_ip, &ctx))?;
    assert!(
        result.candidate.is_none(),
        "missing independent source witness must refuse"
    );
    assert_eq!(result.original, missing_ip);
    assert_eq!(result.context, ctx);

    for coordinates in [
        r#""coordinates":[2,48],"lat":49"#,
        r#""lat":null"#,
        r#""lat":91"#,
        r#""long":181"#,
    ] {
        let invalid = source(1, coordinates);
        let result = plan.project_with_associations(
            invalid.as_bytes(),
            &ctx,
            &associations(invalid.as_bytes(), &ctx),
        )?;
        assert!(
            result.candidate.is_none(),
            "invalid or contradictory axes must refuse: {coordinates}"
        );
        assert_eq!(result.original, invalid.as_bytes());
        assert_eq!(result.context, ctx);
    }
    Ok(())
}

#[test]
fn deprecated_coordinate_pair_and_successors_replay_on_both_registered_releases()
-> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_GEOGRAPHIC_NETWORK_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let catalogue = Catalogue::load(&root)?;
    let ctx = serde_json::to_vec(&context(1, "connection_open"))?;
    for release in [OcsfRelease::V1_9_0, OcsfRelease::V1_10_0] {
        let plan = ConversionPlan::load_for_release(
            &catalogue,
            "ocsf.network_activity.geographic_coordinates",
            release,
        )?;
        for (fields, expected) in [
            (r#""coordinates":[2,48]"#, Some(("2", "48"))),
            (r#""lat":48.00,"long":2.0e0"#, Some(("2.0e0", "48.00"))),
            (
                r#""coordinates":[2,48],"lat":48.00,"long":2.0e0"#,
                Some(("2.0e0", "48.00")),
            ),
            (r#""coordinates":[2,48],"lat":49,"long":2"#, None),
            (r#""coordinates":[2,48],"lat":48,"long":3"#, None),
            (r#""coordinates":null,"lat":48,"long":2"#, None),
        ] {
            let input = source(1, fields).replacen(
                '{',
                &format!(r#"{{"metadata":{{"version":"{}"}},"#, release.version()),
                1,
            );
            let projection = plan.project_with_associations(
                input.as_bytes(),
                &ctx,
                &associations(input.as_bytes(), &ctx),
            )?;
            assert_eq!(projection.original, input.as_bytes());
            assert_eq!(projection.context, ctx);
            let Some(candidate) = projection.candidate.as_deref() else {
                assert!(expected.is_none(), "{} {fields}", release.version());
                continue;
            };
            assert!(
                expected.is_some(),
                "{} accepted {fields}",
                release.version()
            );
            let document = RawDocument::parse(candidate.as_bytes())?;
            let position = document
                .root()
                .get("source")
                .and_then(|v| v.get("geo"))
                .and_then(|v| v.get("location"))
                .and_then(|v| Some((v.at(0)?.number_token()?, v.at(1)?.number_token()?)));
            assert_eq!(position, expected, "{} {fields}", release.version());
        }
    }
    Ok(())
}
