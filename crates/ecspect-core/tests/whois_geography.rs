//! Contact geography preserves exact source coordinates and each contact owner.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociatedLinkedRecordPlan, AssociationDeclaration, OccurrencePair},
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
fn proof(source: &[u8], context: &[u8], linked: bool) -> AssociationDeclaration {
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    AssociationDeclaration {
        source_sha256: hash(source),
        context_sha256: hash(context),
        pairs: (0..2)
            .map(|i| OccurrencePair {
                source: if linked {
                    format!("/osint/{i}/whois/domain_contacts/0")
                } else {
                    format!("/osint/{i}")
                },
                target: if linked {
                    format!("/ecspect/target/whois_contact_link/{i}")
                } else {
                    format!("/threat/indicator/{i}")
                },
            })
            .collect(),
    }
}
#[test]
fn contact_coordinates_preserve_partial_axes_exact_values_ownership_and_replay() -> Result<(), Error>
{
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/osint_inventory".into(),
        },
    )?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/geo-reference.json"
    ))?;
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/geo-declaration.json"
    ))?;
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    )?;
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois_geo"},"threat":{"indicator":[{"id":["A"],"name":"a.test","type":"domain-name"},{"id":["B"],"name":"b.test","type":"domain-name"}]}}),
    )?;
    let source = |location: &str| {
        r#"{"class_uid":5021,"osint":[{"uid":"A","whois":{"domain_contacts":[{"type_id":1,"location":LOCATION}]}},{"uid":"B","whois":{"domain_contacts":[{"type_id":1,"location":{"country":"US","long":-71}}]}}]}"#.replace("LOCATION",location).into_bytes()
    };
    for (location, point, latitude, longitude) in [
        (
            r#"{"city":"Lausanne","country":"CH","region":"CH-VD","lat":48.000000000000000001,"long":2}"#,
            Some("[2,48.000000000000000001]"),
            None,
            None,
        ),
        (
            r#"{"city":"Lausanne","country":"CH","region":"CH-VD","coordinates":[2,48],"lat":4.8e1,"long":2.0}"#,
            Some("[2.0,4.8e1]"),
            None,
            None,
        ),
        (
            r#"{"city":"Lausanne","country":"CH","region":"CH-VD","lat":48}"#,
            None,
            Some("48"),
            None,
        ),
        (
            r#"{"city":"Lausanne","country":"CH","region":"CH-VD","long":2.000000000000000001}"#,
            None,
            None,
            Some("2.000000000000000001"),
        ),
        (
            r#"{"city":"Lausanne","country":"CH","region":"CH-VD"}"#,
            None,
            None,
            None,
        ),
    ] {
        let raw = source(location);
        let out = plan
            .project(&raw, &context, &proof(&raw, &context, false))
            .map_err(|e| Error::Invalid(format!("geo projection {e:?}")))?;
        let value: Value = serde_json::from_str(&out.candidate)?;
        let contact = &value["entity"]["target"][1];
        assert_eq!(
            contact["ecspect"]["domain_contact"]["geo"]["region_iso_code"],
            "CH-VD"
        );
        assert!(
            contact["ecspect"]["domain_contact"]["geo"]
                .get("region_name")
                .is_none()
        );
        match point {
            Some(token) => assert!(out.candidate.contains(&format!("\"location\":{token}"))),
            None => assert!(
                contact["ecspect"]["domain_contact"]["geo"]
                    .get("location")
                    .is_none()
            ),
        };
        assert_eq!(
            contact["ecspect"]["location"]["partial_coordinates"]["latitude"].as_str(),
            latitude
        );
        assert_eq!(
            contact["ecspect"]["location"]["partial_coordinates"]["longitude"].as_str(),
            longitude
        );
        assert_eq!(
            value["entity"]["target"][3]["ecspect"]["location"]["partial_coordinates"]["longitude"],
            "-71"
        );
        assert!(
            value["entity"]["target"][3]["ecspect"]["domain_contact"]["geo"]
                .get("location")
                .is_none()
        );
        assert!(
            !out.unconverted_source_paths
                .iter()
                .any(|p| p.contains("/location/"))
        );
        assert!(out.fields.iter().any(|p| p.source
            == "/osint/1/whois/domain_contacts/0/location/long"
            && p.target == "/entity/target/3/ecspect/location/partial_coordinates/longitude"));
        let replay = plan
            .project_with_linked_associations(
                &raw,
                out.candidate.as_bytes(),
                &proof(&raw, out.candidate.as_bytes(), false),
                &proof(&raw, out.candidate.as_bytes(), true),
            )
            .map_err(|e| Error::Invalid(format!("geo replay {e:?}")))?;
        assert_eq!(out.candidate, replay.candidate);
        let mut conflict = value;
        conflict["entity"]["target"][1]["ecspect"]["domain_contact"]["geo"]["location"] =
            json!([10, 20]);
        let conflict = serde_json::to_vec(&conflict)?;
        assert!(
            plan.project_with_linked_associations(
                &raw,
                &conflict,
                &proof(&raw, &conflict, false),
                &proof(&raw, &conflict, true)
            )
            .is_err()
        );
    }
    for bad in [
        "null",
        "[]",
        "{}",
        r#"{"lat":48}"#,
        r#"{"country":"CH","lat":null}"#,
        r#"{"country":"CH","lat":"48"}"#,
        r#"{"country":"CH","lat":90.000000000000000001}"#,
        r#"{"country":"CH","long":-180.000000000000000001}"#,
        r#"{"country":"CH","coordinates":[1,2,3]}"#,
        r#"{"country":"CH","coordinates":[1,2],"lat":3}"#,
    ] {
        let raw = source(bad);
        assert!(
            plan.project(&raw, &context, &proof(&raw, &context, false))
                .is_err(),
            "accepted {bad}"
        );
    }
    let raw = source(r#"{"country":"CH","lat":48,"desc":"source-only description"}"#);
    let out = plan
        .project(&raw, &context, &proof(&raw, &context, false))
        .map_err(|e| Error::Invalid(format!("geo extra {e:?}")))?;
    assert!(
        out.unconverted_source_paths
            .iter()
            .any(|p| p == "/osint/0/whois/domain_contacts/0/location/desc")
    );
    let mut absent: Value = serde_json::from_slice(&raw)?;
    absent["osint"][0]["whois"]["domain_contacts"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("missing test contact".into()))?
        .remove("location");
    let absent = serde_json::to_vec(&absent)?;
    let absent_out = plan
        .project(&absent, &context, &proof(&absent, &context, false))
        .map_err(|e| Error::Invalid(format!("geo absent {e:?}")))?;
    let absent_value: Value = serde_json::from_str(&absent_out.candidate)?;
    assert!(
        absent_value["entity"]["target"][1]["ecspect"]
            .get("location")
            .is_none()
    );
    assert!(
        plan.project_with_linked_associations(
            &absent,
            out.candidate.as_bytes(),
            &proof(&absent, out.candidate.as_bytes(), false),
            &proof(&absent, out.candidate.as_bytes(), true)
        )
        .is_err()
    );
    let later_bad = String::from_utf8(raw)
        .map_err(|e| Error::Invalid(e.to_string()))?
        .replace("-71", "180.000000000000000001")
        .into_bytes();
    assert!(
        plan.project(&later_bad, &context, &proof(&later_bad, &context, false))
            .is_err()
    );
    let mut wrong_target = declaration.clone();
    wrong_target["linked_records"][0]["linked_records"][0]["geographics"][0]["target_point"] =
        json!("ecspect.whois.as.number");
    assert!(
        AssociatedLinkedRecordPlan::compile(
            &wrong_target,
            &reference,
            "osint_inventory_info",
            &native
        )
        .is_err()
    );
    let mut source_array = reference.clone();
    source_array["objects"]["domain_contact"]["attributes"]["location"]["is_array"] = json!(true);
    assert!(
        AssociatedLinkedRecordPlan::compile(
            &declaration,
            &source_array,
            "osint_inventory_info",
            &native
        )
        .is_err()
    );
    let mut bad = declaration.clone();
    bad["linked_records"][0]["linked_records"][0]["geographics"][0]["source_latitude"] =
        json!("other.lat");
    assert!(
        AssociatedLinkedRecordPlan::compile(&bad, &reference, "osint_inventory_info", &native)
            .is_err()
    );
    let mut bad = reference.clone();
    bad["objects"]["location"]["attributes"]["lat"]["type"] = json!("string_t");
    assert!(
        AssociatedLinkedRecordPlan::compile(&declaration, &bad, "osint_inventory_info", &native)
            .is_err()
    );
    Ok(())
}
