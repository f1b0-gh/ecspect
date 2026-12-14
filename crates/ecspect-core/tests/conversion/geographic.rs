//! Conversion mechanics with explicit native owners; no maintained mapping claim.
use super::*;
use ecspect_core::{
    conversion::{AssociationDeclaration, OccurrencePair, Refusal},
    raw_document::RawDocument,
};
use std::collections::BTreeMap;

pub(super) fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::copy(
        root.join("catalogue/objects/extensions/geolocation_partial_coordinates/main.ncl"),
        f.0.join("catalogue/partial-coordinates.ncl"),
    )?;
    let mut manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    manifest["entries"].as_array_mut().ok_or_else(|| Error::Invalid("entries".into()))?
        .push(json!({"id":"objects/partial","kind":"extension_object","module":"partial-coordinates.ncl"}));
    fs::write(f.0.join("catalogue/manifest.ncl"), nickel(&manifest)?)?;
    // Declare the owners explicitly, including the parent used by the hostname witness.
    let endpoint = json!({"cardinality":"scalar","fields":{
        "domain":{"cardinality":"scalar"},
        "geo":{"cardinality":"scalar","fields":{
            "location":{"cardinality":"scalar"},
            "ecspect.partial_coordinates.latitude":{"cardinality":"scalar"},
            "ecspect.partial_coordinates.longitude":{"cardinality":"scalar"}
        }}
    }});
    for name in ["flags.ncl", "raw.ncl"] {
        let p = f.0.join("catalogue").join(name);
        let mut value = ecspect_core::evaluate(&p, None)?;
        value["schema"]["fields"]["source"] = endpoint.clone();
        value["schema"]["fields"]["destination"] = endpoint.clone();
        fs::write(p, nickel(&value)?)?;
    }
    let mut spec = f.spec()?;
    spec["rules"] = json!([rule("src_endpoint", "source", "source_geo")]);
    Ok((f, spec))
}
fn rule(source: &str, target: &str, id: &str) -> Value {
    json!({"operation":"object_geographic","association_id":id,
        "source_field":source,"source_descend":["location"],"source_object":"location",
        "target_path":format!("{target}.geo.location"),
        "target_latitude_path":format!("{target}.geo.ecspect.partial_coordinates.latitude"),
        "target_longitude_path":format!("{target}.geo.ecspect.partial_coordinates.longitude"),
        "target_object":"objects/partial",
        "witnesses":[{"source_depth":1,"source_field":"hostname","target_depth":1,"target_field":"domain"}],
        "meaning":"Coordinates of the explicitly associated endpoint location; preserve incomplete axes without inventing a point"})
}
fn ctx(activity: u64) -> Value {
    let mut ctx = context(activity);
    ctx["source"] = json!({"domain":"a.example","geo":{}});
    ctx["destination"] = json!({"domain":"b.example","geo":{}});
    ctx
}
fn raw(activity: u64, members: &str) -> String {
    format!(
        r#"{{"class_uid":3002,"activity_id":{activity},"is_mfa":true,"src_endpoint":{{"hostname":"a.example","location":{{{members}}}}},"opaque":9007199254740993}}"#
    )
}
fn declarations(
    source: &[u8],
    context: &[u8],
    pairs: &[(&str, &str, &str)],
) -> BTreeMap<String, AssociationDeclaration> {
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    pairs
        .iter()
        .map(|(id, source_pointer, target_pointer)| {
            (
                (*id).into(),
                AssociationDeclaration {
                    source_sha256: hash(source),
                    context_sha256: hash(context),
                    pairs: vec![OccurrencePair {
                        source: (*source_pointer).into(),
                        target: (*target_pointer).into(),
                    }],
                },
            )
        })
        .collect()
}
fn project<'p, 'd>(
    p: &'p ConversionPlan,
    source: &'d [u8],
    ctx: &'d [u8],
) -> Result<ecspect_core::conversion::Projection<'p, 'd>, Error> {
    p.project_with_associations(
        source,
        ctx,
        &declarations(
            source,
            ctx,
            &[("source_geo", "/src_endpoint/location", "/source/geo")],
        ),
    )
}

#[test]
fn geographic_projection_fixture_is_admitted_by_existing_native_validation() -> Result<(), Error> {
    let (f, _) = fixture()?;
    let plan = f.compile(&f.spec()?)?;
    let source = raw(1, r#""lat":48,"long":2"#);
    let context = serde_json::to_vec(&ctx(1))?;
    let result = plan.project(source.as_bytes(), &context)?;
    assert!(result.candidate.is_some(), "{:?}", result.report);
    Ok(())
}

#[test]
fn geographic_projection_keeps_complete_partial_absent_and_exact_values_on_every_route()
-> Result<(), Error> {
    let (f, spec) = fixture()?;
    let p = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let ctx = serde_json::to_vec(&ctx(activity))?;
        for (members, point, latitude, longitude) in [
            (
                r#""coordinates":[-73.983,40.719]"#,
                Some(("-73.983", "40.719")),
                None,
                None,
            ),
            (
                r#""lat":40.719000000000000001,"long":-73.9830"#,
                Some(("-73.9830", "40.719000000000000001")),
                None,
                None,
            ),
            (r#""lat":0"#, None, Some("0"), None),
            (r#""long":-0.0"#, None, None, Some("-0.0")),
            (
                r#""lat":1e-999999999999999999"#,
                None,
                Some("1e-999999999999999999"),
                None,
            ),
            ("", None, None, None),
        ] {
            let source = raw(activity, members);
            let result = project(&p, source.as_bytes(), &ctx)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
            let parsed = RawDocument::parse(candidate.as_bytes())?;
            let geo = parsed
                .root()
                .get("source")
                .and_then(|n| n.get("geo"))
                .ok_or_else(|| Error::Invalid("target owner missing".into()))?;
            assert_eq!(
                geo.get("location").map(|n| (
                    n.at(0).and_then(|v| v.number_token()),
                    n.at(1).and_then(|v| v.number_token())
                )),
                point.map(|(lon, lat)| (Some(lon), Some(lat)))
            );
            let partial = geo
                .get("ecspect")
                .and_then(|n| n.get("partial_coordinates"));
            assert_eq!(
                partial
                    .and_then(|n| n.get("latitude"))
                    .and_then(|n| n.string()),
                latitude
            );
            assert_eq!(
                partial
                    .and_then(|n| n.get("longitude"))
                    .and_then(|n| n.string()),
                longitude
            );
            assert_eq!(result.original, source.as_bytes());
            assert_eq!(result.context, ctx);
            let replay = project(&p, source.as_bytes(), candidate.as_bytes())?;
            assert_eq!(replay.candidate.as_deref(), Some(candidate));
        }
    }
    Ok(())
}

#[test]
fn geographic_projection_keeps_equal_target_representations_and_refuses_conflicts_atomically()
-> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    let boolean = f.spec()?["rules"][0].clone();
    spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("rules".into()))?
        .insert(0, boolean);
    let p = f.compile(&spec)?;
    let source = raw(1, r#""lat":48,"long":2"#);
    for point in [
        json!([2.0, 48.0]),
        json!({"lon":2,"lat":48}),
        json!({"type":"Point","coordinates":[2,48]}),
    ] {
        let mut context = ctx(1);
        context["source"]["geo"]["location"] = point;
        let bytes = serde_json::to_vec(&context)?;
        let result = project(&p, source.as_bytes(), &bytes)?;
        let candidate: Value = serde_json::from_str(
            result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?,
        )?;
        assert_eq!(candidate["source"], context["source"]);
    }
    for point in [
        json!([3, 48]),
        json!([2, 48, 5]),
        json!("u09tv"),
        Value::Null,
    ] {
        let mut context = ctx(1);
        context["source"]["geo"]["location"] = point;
        let bytes = serde_json::to_vec(&context)?;
        let result = project(&p, source.as_bytes(), &bytes)?;
        assert!(result.candidate.is_none());
        assert!(matches!(
            result.report.refusal,
            Some(Refusal::TargetConflict)
        ));
        assert_eq!(result.context, bytes);
    }
    for members in [
        r#""lat":null"#,
        r#""coordinates":[2,48],"lat":49"#,
        r#""long":180.00000000000000001"#,
    ] {
        let source = raw(1, members);
        let bytes = serde_json::to_vec(&ctx(1))?;
        let result = project(&p, source.as_bytes(), &bytes)?;
        assert!(result.candidate.is_none());
        assert!(matches!(result.report.refusal, Some(Refusal::SourceValue)));
        assert_eq!(result.original, source.as_bytes());
        assert_eq!(result.context, bytes);
    }
    Ok(())
}

#[test]
fn geographic_projection_preserves_partial_text_equivalence_and_exclusive_outputs()
-> Result<(), Error> {
    let (f, spec) = fixture()?;
    let p = f.compile(&spec)?;
    for (members, geo, accepted) in [
        (
            r#""lat":48.0"#,
            json!({"ecspect":{"partial_coordinates":{"latitude":"4.8e1"}}}),
            true,
        ),
        (
            r#""lat":48"#,
            json!({"ecspect":{"partial_coordinates":{"latitude":" 48 "}}}),
            false,
        ),
        (
            r#""lat":48"#,
            json!({"ecspect":{"partial_coordinates":{"latitude":"49"}}}),
            false,
        ),
        (r#""lat":48"#, json!({"location":[2,48]}), false),
        (
            r#""lat":48,"long":2"#,
            json!({"ecspect":{"partial_coordinates":{"latitude":"48"}}}),
            false,
        ),
        ("", json!({"location":[2,48]}), false),
    ] {
        let source = raw(1, members);
        let mut context = ctx(1);
        context["source"]["geo"] = geo;
        let bytes = serde_json::to_vec(&context)?;
        let result = project(&p, source.as_bytes(), &bytes)?;
        assert_eq!(result.candidate.is_some(), accepted, "{:?}", result.report);
        if let Some(candidate) = result.candidate {
            assert_eq!(
                serde_json::from_str::<Value>(&candidate)?["source"],
                context["source"]
            );
        }
    }
    Ok(())
}

#[test]
fn geographic_projection_requires_independent_owner_associations_and_target_admission()
-> Result<(), Error> {
    let (f, spec) = fixture()?;
    let p = f.compile(&spec)?;
    let source = raw(1, r#""lat":48,"long":2"#);
    let context = serde_json::to_vec(&ctx(1))?;
    for pair in [
        ("/src_endpoint/location", "/destination/geo"),
        ("/src_endpoint", "/source/geo"),
    ] {
        let d = declarations(
            source.as_bytes(),
            &context,
            &[("source_geo", pair.0, pair.1)],
        );
        let result = p.project_with_associations(source.as_bytes(), &context, &d)?;
        assert!(result.candidate.is_none());
        assert!(matches!(result.report.refusal, Some(Refusal::Association)));
    }
    let mut bad = ctx(1);
    bad["source"]["domain"] = json!("wrong.example");
    assert!(
        project(&p, source.as_bytes(), &serde_json::to_vec(&bad)?)?
            .candidate
            .is_none()
    );
    let mut bad_spec = spec.clone();
    bad_spec["rules"][0]["target_latitude_path"] =
        json!("destination.geo.ecspect.partial_coordinates.latitude");
    assert!(f.compile(&bad_spec).is_err());
    let path = f.0.join("catalogue/flags.ncl");
    let mut flags = ecspect_core::evaluate(&path, None)?;
    flags["schema"]["fields"]["source"]["fields"]["geo"]["fields"]["location"]["cardinality"] =
        json!("array");
    fs::write(path, nickel(&flags)?)?;
    assert!(f.compile(&spec).is_err());
    Ok(())
}

#[test]
fn geographic_projection_never_merges_owners_and_discards_an_earlier_edit_on_late_conflict()
-> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("rules".into()))?
        .push(rule("dst_endpoint", "destination", "destination_geo"));
    let p = f.compile(&spec)?;
    let source=br#"{"class_uid":3002,"activity_id":1,"src_endpoint":{"hostname":"a.example","location":{"lat":48}},"dst_endpoint":{"hostname":"b.example","location":{"long":2}}}"#;
    let context = serde_json::to_vec(&ctx(1))?;
    let pairs = [
        ("source_geo", "/src_endpoint/location", "/source/geo"),
        (
            "destination_geo",
            "/dst_endpoint/location",
            "/destination/geo",
        ),
    ];
    let result =
        p.project_with_associations(source, &context, &declarations(source, &context, &pairs))?;
    let candidate: Value = serde_json::from_str(
        result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?,
    )?;
    assert_eq!(
        candidate["source"]["geo"],
        json!({"ecspect":{"partial_coordinates":{"latitude":"48"}}})
    );
    assert_eq!(
        candidate["destination"]["geo"],
        json!({"ecspect":{"partial_coordinates":{"longitude":"2"}}})
    );
    let mut bad = ctx(1);
    bad["destination"]["geo"] = json!({"ecspect":{"partial_coordinates":{"longitude":"3"}}});
    let bytes = serde_json::to_vec(&bad)?;
    let result =
        p.project_with_associations(source, &bytes, &declarations(source, &bytes, &pairs))?;
    assert!(result.candidate.is_none());
    assert!(matches!(
        result.report.refusal,
        Some(Refusal::TargetConflict)
    ));
    assert_eq!(result.context, bytes);
    Ok(())
}

#[test]
fn geographic_projection_keeps_output_limits_and_final_native_constraints() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let p = f.compile(&spec)?;
    let members = format!("\"lat\":0.{}", "0".repeat(32_765));
    let source = raw(1, &members);
    let context = serde_json::to_vec(&ctx(1))?;
    let result = project(&p, source.as_bytes(), &context)?;
    assert!(result.candidate.is_none());
    assert!(matches!(result.report.refusal, Some(Refusal::OutputLimit)));
    let path = f.0.join("catalogue/flags.ncl");
    let mut flags = ecspect_core::evaluate(&path, None)?;
    flags["schema"]["fields"]["source"]["fields"]["geo"]["fields"]["location"]["allowed_values"] =
        json!([[0, 0]]);
    fs::write(path, nickel(&flags)?)?;
    let restricted = f.compile(&spec)?;
    let source = raw(1, r#""lat":48,"long":2"#);
    let result = project(&restricted, source.as_bytes(), &context)?;
    assert!(result.candidate.is_none());
    assert!(matches!(
        result.report.refusal,
        Some(Refusal::TargetInvalid)
    ));
    assert!(result.report.target_validation.is_some());
    Ok(())
}
