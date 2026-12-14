use super::*;
use crate::raw_document::RawDocument;
use serde_json::{Value, json};

fn reference(owner: &str, array: bool) -> Value {
    json!({"classes":{"test":{"uid":42,"attributes":{"locations":{
        "type":"object_t","object_type":owner,"is_array":array}}}},
        "objects":{owner:{"attributes":{}}}})
}
fn plan(array: bool) -> Result<GeographicSourcePlan, Error> {
    GeographicSourcePlan::new(SourceObjectSelector::from_reference(
        &reference("location", array),
        "test",
        &["locations"],
    )?)
}
fn tokens<'a>(coordinates: &Coordinates<'a>) -> (Option<&'a str>, Option<&'a str>) {
    match coordinates {
        Coordinates::Absent => (None, None),
        Coordinates::Latitude(latitude) => (None, latitude.number_token()),
        Coordinates::Longitude(longitude) => (longitude.number_token(), None),
        Coordinates::Point {
            longitude,
            latitude,
        } => (longitude.number_token(), latitude.number_token()),
    }
}

#[test]
fn geographic_source_pairs_keep_axis_order_exact_tokens_and_modern_precedence()
-> Result<(), Box<dyn std::error::Error>> {
    let plan = plan(false)?;
    for (members, expected) in [
        (
            r#""coordinates":[-73.983,40.719]"#,
            (Some("-73.983"), Some("40.719")),
        ),
        (
            r#""lat":40.719000000000000001,"long":-73.983"#,
            (Some("-73.983"), Some("40.719000000000000001")),
        ),
        (
            r#""coordinates":[-73.983,40.719],"lat":40719e-3,"long":-73.9830"#,
            (Some("-73.9830"), Some("40719e-3")),
        ),
        (
            r#""coordinates":[-73.983,40.719],"lat":40.7190"#,
            (Some("-73.983"), Some("40.7190")),
        ),
        (
            r#""coordinates":[-0,0e999999999999999999],"long":0.0"#,
            (Some("0.0"), Some("0e999999999999999999")),
        ),
    ] {
        let text = format!(r#"{{"class_uid":42,"locations":{{{members}}}}}"#);
        let raw = RawDocument::parse(text.as_bytes())?;
        let selected = plan.select(&raw)?;
        assert_eq!(selected.occurrences.len(), 1);
        assert_eq!(tokens(&selected.occurrences[0].coordinates), expected);
        assert_eq!(raw.write_compact()?, text);
    }
    Ok(())
}

#[test]
fn geographic_source_partial_coordinates_never_join_across_occurrences()
-> Result<(), Box<dyn std::error::Error>> {
    let raw = RawDocument::parse(
        br#"{"class_uid":42,"locations":[{}, {"lat":0}, {"long":-0}, {"lat":1,"long":2}]}"#,
    )?;
    let selected = plan(true)?.select(&raw)?;
    assert_eq!(selected.occurrences.len(), 4);
    assert_eq!(
        selected
            .occurrences
            .iter()
            .map(|v| tokens(&v.coordinates))
            .collect::<Vec<_>>(),
        [
            (None, None),
            (None, Some("0")),
            (Some("-0"), None),
            (Some("2"), Some("1"))
        ]
    );
    for (i, occurrence) in selected.occurrences.iter().enumerate() {
        assert_eq!(occurrence.source.pointer, format!("/locations/{i}"));
        assert!(occurrence.source.ancestors.is_empty());
    }
    Ok(())
}

#[test]
fn geographic_source_exact_bounds_do_not_round_or_expand_exponents()
-> Result<(), Box<dyn std::error::Error>> {
    let plan = plan(false)?;
    for members in [
        r#""lat":90,"long":-180"#,
        r#""lat":-90,"long":180"#,
        r#""lat":9e1,"long":180.000000000000000000"#,
        r#""lat":1e-999999999999999999999,"long":-1e-999999999999999999999"#,
    ] {
        let text = format!(r#"{{"class_uid":42,"locations":{{{members}}}}}"#);
        let raw = RawDocument::parse(text.as_bytes())?;
        let selected = plan.select(&raw)?;
        assert!(matches!(
            selected.occurrences[0].coordinates,
            Coordinates::Point { .. }
        ));
    }
    for (members, field) in [
        (r#""lat":90.000000000000000001"#, "lat"),
        (r#""lat":-90.000000000000000001"#, "lat"),
        (r#""long":180.000000000000000001"#, "long"),
        (r#""long":-180.000000000000000001"#, "long"),
        (r#""lat":1e999999999999999999999"#, "lat"),
        (r#""coordinates":[0,90.000000000000000001]"#, "coordinates"),
    ] {
        let text = format!(r#"{{"class_uid":42,"locations":{{{members}}}}}"#);
        let raw = RawDocument::parse(text.as_bytes())?;
        assert!(
            matches!(plan.select(&raw), Err(GeographicError::Coordinate {
            field: actual, reason: CoordinateRefusal::Range, ..
        }) if actual == field),
            "accepted or wrong reason: {members}"
        );
    }
    Ok(())
}

#[test]
fn geographic_source_redundant_conflicts_refuse_without_partial_results()
-> Result<(), Box<dyn std::error::Error>> {
    for (members, field) in [
        (r#""coordinates":[1,2],"lat":2.000000000000000001"#, "lat"),
        (r#""coordinates":[1,2],"long":1.000000000000000001"#, "long"),
    ] {
        let text =
            format!(r#"{{"class_uid":42,"locations":[{{"lat":0,"long":0}},{{{members}}}]}}"#);
        let raw = RawDocument::parse(text.as_bytes())?;
        let error = match plan(true)?.select(&raw) {
            Err(error) => error,
            Ok(_) => return Err("conflicting source accepted".into()),
        };
        assert!(
            matches!(&error, GeographicError::Coordinate {pointer, field: actual,
            reason: CoordinateRefusal::Conflict} if pointer == "/locations/1" && *actual == field)
        );
        assert!(!error.to_string().contains("000000000000000001"));
        assert_eq!(raw.write_compact()?, text);
    }
    Ok(())
}

#[test]
fn geographic_source_refuses_present_null_wrong_types_and_non_ocsf_point_forms()
-> Result<(), Box<dyn std::error::Error>> {
    let plan = plan(false)?;
    for value in ["null", "true", "\"12\"", "[]", "{}"] {
        for field in ["lat", "long"] {
            let text = format!(r#"{{"class_uid":42,"locations":{{"{field}":{value}}}}}"#);
            let raw = RawDocument::parse(text.as_bytes())?;
            assert!(
                matches!(
                    plan.select(&raw),
                    Err(GeographicError::Coordinate {
                        reason: CoordinateRefusal::Type,
                        ..
                    })
                ),
                "{text}"
            );
        }
    }
    for value in [
        "null",
        "true",
        "[]",
        "[1]",
        "[1,2,3]",
        "[1,null]",
        "[\"1\",2]",
        "\"dr5regw3pg\"",
        r#"{"lat":2,"lon":1}"#,
        r#"{"type":"Point","coordinates":[1,2]}"#,
    ] {
        let text =
            format!(r#"{{"class_uid":42,"locations":{{"coordinates":{value},"lat":2,"long":1}}}}"#);
        let raw = RawDocument::parse(text.as_bytes())?;
        assert!(
            plan.select(&raw).is_err(),
            "invalid deprecated field ignored: {text}"
        );
    }
    Ok(())
}

#[test]
fn geographic_source_keeps_absence_empty_collection_and_traversal_errors()
-> Result<(), Box<dyn std::error::Error>> {
    let plan = plan(true)?;
    let raw = RawDocument::parse(br#"{"class_uid":42}"#)?;
    let selected = plan.select(&raw)?;
    assert_eq!(selected.absent, ["/locations"]);
    assert!(selected.occurrences.is_empty());
    let raw = RawDocument::parse(br#"{"class_uid":42,"locations":[]}"#)?;
    let selected = plan.select(&raw)?;
    assert_eq!(selected.empty_collections, ["/locations"]);
    assert!(selected.absent.is_empty());
    for text in [
        r#"{"class_uid":43,"locations":[]}"#,
        r#"{"class_uid":42,"locations":null}"#,
        r#"{"class_uid":42,"locations":{}}"#,
        r#"{"class_uid":42,"locations":[null]}"#,
    ] {
        let raw = RawDocument::parse(text.as_bytes())?;
        let error = match plan.select(&raw) {
            Err(error) => error,
            Ok(_) => return Err("invalid source shape accepted".into()),
        };
        assert!(matches!(error, GeographicError::Traversal(_)));
        assert!(std::error::Error::source(&error).is_some());
    }
    Ok(())
}

#[test]
fn geographic_source_accepts_only_the_two_reviewed_source_object_types() -> Result<(), Error> {
    for owner in ["location", "unmanned_system_operating_area", "process"] {
        let selector =
            SourceObjectSelector::from_reference(&reference(owner, false), "test", &["locations"])?;
        assert_eq!(
            GeographicSourcePlan::new(selector).is_ok(),
            owner != "process"
        );
    }
    Ok(())
}

#[test]
fn geographic_source_pinned_network_and_uas_occurrences() -> Result<(), Box<dyn std::error::Error>>
{
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let bytes = std::fs::read(root.join("reference/ocsf/1.9.0.ncl"))?;
    let reference = super::super::evaluate_verified(&bytes, super::super::SOURCE_SHA)?;
    for (class, uid, path, value) in [
        (
            "network_activity",
            4001,
            vec!["src_endpoint", "location"],
            r#""src_endpoint":{"location":{"coordinates":[-73.983,40.719]}}"#,
        ),
        (
            "drone_flights_activity",
            8001,
            vec!["unmanned_system_operating_area"],
            r#""unmanned_system_operating_area":{"lat":40.719,"long":-73.983}"#,
        ),
        (
            "airborne_broadcast_activity",
            8002,
            vec!["unmanned_system_operating_area"],
            r#""unmanned_system_operating_area":{"lat":40.719,"long":-73.983}"#,
        ),
    ] {
        let selector = SourceObjectSelector::from_reference(&reference, class, &path)?;
        assert_eq!(selector.source_sha256(), super::super::SOURCE_SHA);
        let plan = GeographicSourcePlan::new(selector)?;
        let text = format!(r#"{{"class_uid":{uid},{value}}}"#);
        let raw = RawDocument::parse(text.as_bytes())?;
        let selected = plan.select(&raw)?;
        assert_eq!(selected.occurrences.len(), 1);
        assert_eq!(
            tokens(&selected.occurrences[0].coordinates),
            (Some("-73.983"), Some("40.719"))
        );
    }
    Ok(())
}
