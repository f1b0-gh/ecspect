//! Actual CLI CSV metadata for the nested OCSF message presence contract.
use super::*;

#[test]
fn message_uid_csv_retains_profiles_nested_presence_and_both_members() -> Result<(), Error> {
    let f = Fixture::new()?;
    let module = "objects/extensions/ai_message_context/main.ncl";
    fs::create_dir_all(f.0.join("catalogue/objects/extensions/ai_message_context"))?;
    let mut manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    manifest["entries"]
        .as_array_mut()
        .ok_or("entries")?
        .push(json!({
            "id":"objects/extensions/ai_message_context","kind":"extension_object","module":module
        }));
    f.write("catalogue/manifest.ncl", &manifest)?;
    f.write(
        &format!("catalogue/{module}"),
        &json!({
            "name":"ai_message_context","instantiated_as":"ai_message_context","roles":["target"],
            "fields":[{"path":"event.ecspect.ai_message_context.uid","type":"keyword"},
                      {"path":"event.ecspect.ai_message_context.uid_numeric","type":"long"}]
        }),
    )?;
    let mut aliases =
        ecspect_core::evaluate(&f.0.join("correspondences/catalogue_manifest.ncl"), None)?;
    aliases["entries"]
        .as_array_mut()
        .ok_or("aliases")?
        .push(json!({"yaml":"message","entry":module}));
    f.write("correspondences/catalogue_manifest.ncl", &aliases)?;
    for path in ["catalogue/auth.ncl", "catalogue/raw.ncl"] {
        let mut definition = ecspect_core::evaluate(&f.0.join(path), None)?;
        definition["schema"]["fields"]["event.ecspect.ai_message_context"] = json!({
            "cardinality":"scalar","fields":{"uid":{"cardinality":"scalar"},"uid_numeric":{"cardinality":"scalar"}}
        });
        f.write(path, &definition)?;
    }
    let pin = snapshot::capture(&f.0)?.files["reference/ocsf/1.9.0.ncl"].clone();
    let spec = json!({"format_version":1,"id":"ocsf.authentication.message_uid_pair",
        "source":{"version":"1.9.0","class":"authentication","class_uid":3002,"nickel_sha256":pin},
        "routes":[{"source_activities":[1,2,3,4,5,6,7],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":[]}},
                  {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],
        "rules":[{"operation":"singleton_uid_pair","source_field":"message_context","source_descend":[],
            "source_object":"message_context","target_path":"event.ecspect.ai_message_context.uid",
            "target_numeric_path":"event.ecspect.ai_message_context.uid_numeric",
            "target_object":"objects/extensions/ai_message_context",
            "meaning":"Preserve the reported message identifiers; application/service facts remain independently supplied."}]
    });
    let declaration = "correspondences/native/authentication_message_uid_pair.ncl";
    f.write(declaration, &spec)?;
    f.write(
        "correspondences/native/manifest.ncl",
        &json!({"format_version":1,"entries":[{
            "id":"ocsf.authentication.message_uid_pair","file":"authentication_message_uid_pair.ncl"
        }]}),
    )?;
    let snapshot = snapshot::capture(&f.0)?;
    let output = f.0.join("message-audit");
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
        assert_eq!(
            row["source_resolution"]["profiles"],
            json!(["ai_operation"])
        );
        let presence = &row["target_context"]["source_predicate"]["owner_presence_plan"];
        assert_eq!(presence["at_least_one"], json!(["application", "service"]));
        for child in ["application", "service"] {
            let constraint = &presence["fields"][child];
            assert_eq!(constraint["type"], "object");
            assert_eq!(
                constraint["presence_plan"]["at_least_one"],
                json!(["name", "uid"])
            );
            assert_eq!(
                constraint["presence_plan"]["fields"]["uid"]["empty"],
                "preserved"
            );
        }
    }
    if let Some(path) = env::var_os("ECSPECT_MESSAGE_UID_CSV_CAPTURE") {
        let capture = PathBuf::from(path);
        fs::create_dir(&capture)?;
        fs::copy(
            output.join("field-correspondences.csv"),
            capture.join("field-correspondences.csv"),
        )?;
        fs::write(
            capture.join("inputs.json"),
            serde_json::to_vec_pretty(&json!({
                "spec":spec,"declaration":declaration,"rule_sha256":snapshot.files[declaration],
                "catalogue_sha256":snapshot.sha256,"scope":"CLI metadata fixture; maintained class conversions qualified separately"
            }))?,
        )?;
    }
    Ok(())
}
