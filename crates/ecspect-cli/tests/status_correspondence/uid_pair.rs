use super::*;

#[test]
fn uid_pair_csv_keeps_two_fields_the_signed_domain_and_source_requirements() -> Result<(), Error> {
    let f = Fixture::new()?;
    let mut manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    manifest["entries"].as_array_mut().ok_or("entries")?.push(
        json!({"id":"objects/schema_pair","kind":"extension_object","module":"schema_pair.ncl"}),
    );
    f.write("catalogue/manifest.ncl", &manifest)?;
    f.write(
        "catalogue/schema_pair.ncl",
        &json!({"name":"schema_pair","instantiated_as":"schema_pair","roles":["target"],"fields":[
            {"path":"event.ecspect.schema_pair.identifier","type":"keyword"},
            {"path":"event.ecspect.schema_pair.numeric_identifier","type":"long"}
        ]}),
    )?;
    let mut aliases =
        ecspect_core::evaluate(&f.0.join("correspondences/catalogue_manifest.ncl"), None)?;
    aliases["entries"]
        .as_array_mut()
        .ok_or("aliases")?
        .push(json!({"yaml":"schema_pair","entry":"schema_pair.ncl"}));
    f.write("correspondences/catalogue_manifest.ncl", &aliases)?;
    for path in ["catalogue/auth.ncl", "catalogue/raw.ncl"] {
        let mut v = ecspect_core::evaluate(&f.0.join(path), None)?;
        v["schema"]["fields"]["event.ecspect.schema_pair"] = json!({"cardinality":"scalar","fields":{"identifier":{"cardinality":"scalar"},"numeric_identifier":{"cardinality":"scalar"}}});
        f.write(path, &v)?;
    }
    let pin = snapshot::capture(&f.0)?.files["reference/ocsf/1.9.0.ncl"].clone();
    f.write("correspondences/native/pair.ncl",&json!({"format_version":1,"id":"ocsf.authentication.uid_pair",
        "source":{"version":"1.9.0","class":"authentication","class_uid":3002,"nickel_sha256":pin},
        "routes":[{"source_activities":[1,2,3,4,5,6,7],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":[]}},
                  {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],
        "rules":[{"operation":"singleton_uid_pair","source_field":"metadata","source_descend":["extension"],"source_object":"extension",
            "target_path":"event.ecspect.schema_pair.identifier","target_numeric_path":"event.ecspect.schema_pair.numeric_identifier",
            "target_object":"objects/schema_pair","meaning":"Reported extension pair; not a claim of decimal equivalence or complete source validation."}]
    }))?;
    f.write("correspondences/native/manifest.ncl",&json!({"format_version":1,"entries":[{"id":"ocsf.authentication.uid_pair","file":"pair.ncl"}]}))?;
    let output = f.0.join("uid-pair-audit");
    let result = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&output)
        .output()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(output.join("fields.json"))?)?;
    assert_eq!(rows.len(), 2);
    for (member, target, kind) in [
        ("uid", "identifier", "string"),
        ("uid_numeric", "numeric_identifier", "signed_integer"),
    ] {
        let row = rows
            .iter()
            .find(|r| r["canonical"] == format!("objects.extension.attributes.{member}"))
            .ok_or("pair row")?;
        let p = &row["target_context"]["source_predicate"];
        assert_eq!(p["field"], format!("metadata.extension.{member}"));
        assert_eq!(
            p["target_pair"],
            json!([
                "event.ecspect.schema_pair.identifier",
                "event.ecspect.schema_pair.numeric_identifier"
            ])
        );
        assert_eq!(p["type"], kind);
        assert_eq!(p["atomic"], true);
        assert_eq!(
            p["owner_presence_plan"]["scope"],
            "required_and_presence_constraint_members_only"
        );
        assert_eq!(
            p["owner_presence_plan"]["fields"]["version"]["required"],
            true
        );
        assert_eq!(
            p["owner_presence_plan"]["fields"]["uid"]["empty"],
            "preserved"
        );

        assert_eq!(p["decimal_equivalence_asserted"], false);
        assert_eq!(p["parent_conversion"], "partial");
        assert_eq!(p["required_owner_members"], json!(["version"]));
        assert_eq!(
            p["owner_constraints"],
            json!({"at_least_one":["name","uid"]})
        );
        assert_eq!(p["source_parents"][0]["required"], true);
        assert_eq!(p["source_parents"][1]["required"], false);
        assert!(
            serde_json::to_string(row)?.contains(&format!("event.ecspect.schema_pair.{target}"))
        );
        if member == "uid_numeric" {
            assert_eq!(p["minimum"], json!(i64::MIN));
            assert_eq!(p["maximum"], json!(i64::MAX));
            assert_eq!(p["requires_uid"], "metadata.extension.uid");
        }
    }
    let csv = fs::read_to_string(output.join("field-correspondences.csv"))?;
    assert_eq!(csv.matches("decimal_equivalence_asserted").count(), 2);
    assert!(csv.contains("objects.extension.attributes.uid_numeric"));
    Ok(())
}
