//! Exercise the production audit and retain its actual CSV for independent decoding.
use super::*;

#[test]
fn geographic_csv_preserves_axes_authorities_provenance_and_partial_scope() -> Result<(), Error> {
    let f = Fixture::new()?;
    let module = "partial.ncl";
    let maintained = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::copy(
        maintained.join("catalogue/objects/extensions/geolocation_partial_coordinates/main.ncl"),
        f.0.join("catalogue").join(module),
    )?;
    let mut manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    manifest["entries"]
        .as_array_mut()
        .ok_or("entries")?
        .push(json!({
            "id":"objects/partial","kind":"extension_object","module":module
        }));
    f.write("catalogue/manifest.ncl", &manifest)?;
    let mut aliases =
        ecspect_core::evaluate(&f.0.join("correspondences/catalogue_manifest.ncl"), None)?;
    aliases["entries"]
        .as_array_mut()
        .ok_or("aliases")?
        .push(json!({"yaml":"partial","entry":module}));
    f.write("correspondences/catalogue_manifest.ncl", &aliases)?;
    for path in ["catalogue/auth.ncl", "catalogue/raw.ncl"] {
        let mut definition = ecspect_core::evaluate(&f.0.join(path), None)?;
        definition["schema"]["fields"]["source"] = json!({"cardinality":"scalar","fields":{
            "domain":{"cardinality":"scalar"},
            "geo":{"cardinality":"scalar","fields":{
                "location":{"cardinality":"scalar"},
                "ecspect.partial_coordinates.latitude":{"cardinality":"scalar"},
                "ecspect.partial_coordinates.longitude":{"cardinality":"scalar"}
            }}
        }});
        f.write(path, &definition)?;
    }
    let pin = snapshot::capture(&f.0)?.files["reference/ocsf/1.9.0.ncl"].clone();
    let mut spec = json!({"format_version":1,"id":"ocsf.authentication.geographic",
        "source":{"version":"1.9.0","class":"authentication","class_uid":3002,"nickel_sha256":pin},
        "routes":[{"source_activities":[1,2,3,4,5,6,7],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":[]}},
            {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],
        "rules":[{"operation":"object_geographic","association_id":"source_geo",
            "source_field":"src_endpoint","source_descend":["location"],"source_object":"location",
            "target_path":"source.geo.location",
            "target_latitude_path":"source.geo.ecspect.partial_coordinates.latitude",
            "target_longitude_path":"source.geo.ecspect.partial_coordinates.longitude",
            "target_object":"objects/partial",
            "witnesses":[{"source_depth":1,"source_field":"hostname","target_depth":1,"target_field":"domain"}],
            "meaning":"Fixture of explicitly associated endpoint coordinates; complete source conformance is not certified."}]
    });
    let declaration = "correspondences/native/geographic.ncl";
    f.write(declaration, &spec)?;
    f.write(
        "correspondences/native/manifest.ncl",
        &json!({"format_version":1,"entries":[{
            "id":"ocsf.authentication.geographic","file":"geographic.ncl"
        }]}),
    )?;
    let input = snapshot::capture(&f.0)?;
    let output = f.0.join("geographic-audit");
    let command = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .args(["crosswalk-audit"])
        .arg(&f.0)
        .arg(&output)
        .output()?;
    assert!(
        command.status.success(),
        "{}",
        String::from_utf8_lossy(&command.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(output.join("fields.json"))?)?;
    assert_eq!(rows.len(), 5);
    for row in &rows {
        let context = &row["target_context"];
        let condition = &context["source_predicate"];
        assert!(
            context["source_description"]
                .as_str()
                .is_some_and(|s| !s.is_empty())
        );
        assert_eq!(
            condition["source_pair_order"],
            json!(["longitude", "latitude"])
        );
        assert_eq!(condition["latitude_bounds"], json!([-90, 90]));
        assert_eq!(condition["longitude_bounds"], json!([-180, 180]));
        assert_eq!(
            condition["source_validation"],
            "selected_coordinate_facts_not_complete_OCSF_conformance"
        );
        assert_eq!(condition["parent_conversion"], "partial");
        assert_eq!(condition["redundant_source_disagreement"], "refused");
        assert_eq!(condition["final_native_target_validation"], "required");
        assert_eq!(condition["witnesses"], spec["rules"][0]["witnesses"]);
        assert_eq!(row["semantic_equivalence"], "not_certified");
        assert_eq!(row["provenance"]["declaration"], declaration);
        if row["target"] == "source.geo.location" {
            assert_eq!(row["target_type"], "geo_point");
            assert_eq!(row["nickel_definitions"], json!([]));
            assert_eq!(context["ecs_reference"]["field"], "source.geo.location");
        } else {
            assert_eq!(row["target_type"], "keyword");
            assert_eq!(row["nickel_definitions"], json!([module]));
            assert!(context.get("ecs_reference").is_none());
        }
    }
    if let Some(path) = env::var_os("ECSPECT_GEOGRAPHIC_CSV_CAPTURE") {
        let capture = PathBuf::from(path);
        fs::create_dir(&capture)?;
        for name in [
            "field-correspondences.csv",
            "correspondence-groups.csv",
            "fields.json",
            "inputs.json",
        ] {
            fs::copy(output.join(name), capture.join(name))?;
        }
        fs::write(
            capture.join("fixture.json"),
            serde_json::to_vec_pretty(&json!({
                "spec":spec,"declaration":declaration,"rule_sha256":input.files[declaration],
                "catalogue_sha256":input.sha256,"scope":"Synthetic CLI metadata fixture, no maintained coverage credit"
            }))?,
        )?;
    }
    // A plausible field path is insufficient without an independent owner witness.
    spec["rules"][0]["witnesses"] = json!([]);
    f.write(declaration, &spec)?;
    let invalid = f.0.join("invalid-audit");
    let refusal = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&invalid)
        .output()?;
    assert!(!refusal.status.success());
    assert!(!invalid.join("field-correspondences.csv").exists());
    Ok(())
}
