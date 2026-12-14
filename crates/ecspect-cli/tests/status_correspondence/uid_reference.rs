//! Export evidence must identify both members and their occurrence associations.
use super::*;

#[test]
fn uid_reference_csv_preserves_owner_scalar_field_and_array_field_modes() -> Result<(), Error> {
    let f = Fixture::new()?;
    let mut parent_manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    parent_manifest["entries"].as_array_mut().ok_or("entries missing")?.push(json!({
        "id":"objects/source_schema_metadata","kind":"extension_object","module":"source_schema_metadata.ncl"
    }));
    f.write("catalogue/manifest.ncl", &parent_manifest)?;
    f.write(
        "catalogue/source_schema_metadata.ncl",
        &json!({
            "name":"source_schema_metadata","instantiated_as":"source_schema","roles":["target"],
            "fields":[{"path":"event.ecspect.source_schema.version","type":"keyword"},{"path":"event.ecspect.source_schema.identifiers","type":"keyword"}]
        }),
    )?;

    let module = "objects/extensions/source_schema_extensions/main.ncl";
    fs::create_dir_all(f.0.join("catalogue/objects/extensions/source_schema_extensions"))?;
    let mut manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    manifest["entries"].as_array_mut().ok_or("entries")?.push(json!({
        "id":"objects/extensions/source_schema_extensions","kind":"extension_object","module":module
    }));
    f.write("catalogue/manifest.ncl", &manifest)?;
    f.write(&format!("catalogue/{module}"),&json!({
        "name":"source_schema_extensions","instantiated_as":"extensions","within":["source_schema_metadata"],"roles":["target"],
        "fields":[
            {"path":"event.ecspect.source_schema.extensions.identifier","type":"keyword"},
            {"path":"event.ecspect.source_schema.extensions.numeric_identifier","type":"long"},
            {"path":"event.ecspect.source_schema.extensions.version","type":"keyword"},
            {"path":"event.ecspect.source_schema.extensions.parent_ref","type":"keyword"}
        ]
    }))?;
    let mut aliases =
        ecspect_core::evaluate(&f.0.join("correspondences/catalogue_manifest.ncl"), None)?;
    aliases["entries"]
        .as_array_mut()
        .ok_or("aliases")?
        .push(json!({"yaml":"extension","entry":module}));
    aliases["entries"]
        .as_array_mut()
        .ok_or("aliases")?
        .push(json!({"yaml":"schema-parent","entry":"source_schema_metadata.ncl"}));
    f.write("correspondences/catalogue_manifest.ncl", &aliases)?;
    for path in ["catalogue/auth.ncl", "catalogue/raw.ncl"] {
        let mut definition = ecspect_core::evaluate(&f.0.join(path), None)?;
        definition["schema"]["fields"]["event.ecspect.source_schema"] = json!({"cardinality":"scalar","fields":{
            "version":{"cardinality":"scalar"},
            "identifiers":{"cardinality":"array"},
            "extensions":{"cardinality":"array","fields":{
                "identifier":{"cardinality":"scalar"},"numeric_identifier":{"cardinality":"scalar"},"version":{"cardinality":"scalar"},"parent_ref":{"cardinality":"scalar"}
            }}
        }});
        f.write(path, &definition)?;
    }
    let pin = snapshot::capture(&f.0)?.files["reference/ocsf/1.9.0.ncl"].clone();
    let mut spec = json!({"format_version":1,"id":"ocsf.authentication.extensions_uid_pair",
        "source":{"version":"1.9.0","class":"authentication","class_uid":3002,"nickel_sha256":pin},
        "routes":[{"source_activities":[1,2,3,4,5,6,7],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":[]}},
                  {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],
        "rules":[{"operation":"object_uid_pair","association_id":"extensions","source_field":"metadata","source_descend":["extensions"],
            "source_object":"extension","target_path":"event.ecspect.source_schema.extensions.identifier",
            "target_numeric_path":"event.ecspect.source_schema.extensions.numeric_identifier","target_object":"objects/extensions/source_schema_extensions",
            "witnesses":[{"source_depth":0,"source_field":"version","target_depth":0,"target_field":"version"}],
            "meaning":"Preserve both identifiers at explicitly associated extension occurrences."}]
    });
    let mut references = json!([{"source_depth":1,"source_field":"version",
        "target_depth":0,"target_field":"parent_ref",
        "referenced_owner":"event.ecspect.source_schema","referenced_field":"version"}]);
    let mut baseline: Option<Vec<Value>> = None;
    for mode in [
        "without-references",
        "with-references",
        "reference-only",
        "field-reference-only",
        "field-array-reference-only",
    ] {
        let with_references = mode != "without-references";
        let with_direct = matches!(mode, "without-references" | "with-references");
        if mode == "field-reference-only" {
            references[0]["reference_target"] = json!("field");
        }
        if mode == "field-array-reference-only" {
            references[0]["reference_target"] = json!("field");
            references[0]["referenced_field"] = json!("identifiers");
        }
        if !with_direct {
            spec["rules"][0]["witnesses"] = json!([]);
        }
        if with_references {
            spec["rules"][0]["reference_witnesses"] = references.clone();
        }
        f.write(
            "correspondences/native/authentication_extensions_uid_pair.ncl",
            &spec,
        )?;
        f.write("correspondences/native/manifest.ncl",&json!({"format_version":1,"entries":[{
        "id":"ocsf.authentication.extensions_uid_pair","file":"authentication_extensions_uid_pair.ncl"
    }]}))?;
        let label = mode;
        let output = f.0.join(label);
        let command = Command::new(env!("CARGO_BIN_EXE_ecspect"))
            .arg("crosswalk-audit")
            .arg(&f.0)
            .arg(&output)
            .output()?;
        assert!(
            command.status.success(),
            "{}",
            String::from_utf8_lossy(&command.stderr)
        );
        let rows: Vec<Value> = serde_json::from_slice(&fs::read(output.join("fields.json"))?)?;
        assert_eq!(rows.len(), 2);
        for row in &rows {
            let predicate = &row["target_context"]["source_predicate"];
            assert_eq!(predicate["association"], "explicit_exhaustive_bijection");
            assert_eq!(predicate["association_id"], "extensions");
            assert_eq!(predicate["source_parents"][0]["array"], "refused");
            assert_eq!(
                predicate["source_parents"][1]["array"],
                "preserved_occurrences"
            );
            // OCSF extension.version remains required independently of identity witnesses.
            assert_eq!(predicate["required_owner_members"], json!(["version"]));
            assert_eq!(predicate["parent_conversion"], "partial");
            assert_eq!(predicate["decimal_equivalence_asserted"], false);
            assert_eq!(predicate["witnesses"], spec["rules"][0]["witnesses"]);
            if with_references {
                assert_eq!(predicate["reference_witnesses"], references);
            } else {
                assert!(predicate.get("reference_witnesses").is_none());
            }
            if predicate["type"] == "signed_integer" {
                assert_eq!(predicate["minimum"], i64::MIN);
                assert_eq!(predicate["maximum"], i64::MAX);
                assert_eq!(predicate["requires_uid"], "metadata.extensions.uid");
            } else {
                assert_eq!(predicate["type"], "string");
                assert_eq!(
                    predicate["required_when_present"],
                    "metadata.extensions.uid_numeric"
                );
            }
        }
        let mut predicates: Vec<Value> = rows
            .iter()
            .map(|r| r["target_context"]["source_predicate"].clone())
            .collect();
        for predicate in &mut predicates {
            predicate
                .as_object_mut()
                .ok_or("predicate object required")?
                .remove("reference_witnesses");
        }
        if with_references {
            let mut expected = baseline.as_ref().ok_or("baseline missing")?.clone();
            if !with_direct {
                for predicate in &mut expected {
                    predicate["witnesses"] = json!([]);
                }
            }
            assert_eq!(expected, predicates);
        } else {
            baseline = Some(predicates);
        }
        if let Some(capture) = env::var_os("ECSPECT_UID_REFERENCE_CSV_CAPTURE") {
            let capture = PathBuf::from(capture).join(label);
            fs::create_dir(&capture)?;
            fs::copy(
                output.join("field-correspondences.csv"),
                capture.join("field-correspondences.csv"),
            )?;
            fs::copy(output.join("fields.json"), capture.join("fields.json"))?;
            let snapshot = snapshot::capture(&f.0)?;
            fs::write(
                capture.join("inputs.json"),
                serde_json::to_vec_pretty(&json!({
                    "spec":spec,"catalogue_sha256":snapshot.sha256,
                    "rule_sha256":snapshot.files["correspondences/native/authentication_extensions_uid_pair.ncl"]
                }))?,
            )?;
        }
    }
    Ok(())
}
