use super::*;

const ALGORITHMS: [&str; 20] = [
    "md5",
    "sha1",
    "sha256",
    "sha512",
    "ssdeep",
    "tlsh",
    "quickxorhash",
    "sha224",
    "sha384",
    "sha512_224",
    "sha512_256",
    "sha3_224",
    "sha3_256",
    "sha3_384",
    "sha3_512",
    "xxh3_64",
    "xxh3_128",
    "imphash",
    "npf",
    "hassh",
];
const ENCODINGS: [&str; 3] = ["hex", "base64", "base64url"];
const SERIALIZATIONS: [&str; 8] = [
    "flat",
    "jcs",
    "jws",
    "cose",
    "dsse",
    "authenticode",
    "code_signing",
    "app_package",
];

fn component(stem: &str, values: &[&str]) -> Value {
    json!({
        "target_path":format!("ecspect.target.event.hash_{stem}"),
        "target_label_path":format!("event.ecspect.hash_unmapped.{stem}_label"),
        "target_unmapped_path":format!("event.ecspect.hash_unmapped.{stem}_code"),
        "known_values":values.iter().enumerate().map(|(i,v)|json!({"source_id":i+1,"target_value":v})).collect::<Vec<_>>()
    })
}

fn rule() -> Value {
    json!({
        "operation":"raw_data_fingerprint", "source_field":"raw_data_hash",
        "source_object":"fingerprint", "target_path":"event.hash",
        "metadata_object":"objects/hash_metadata", "unmapped_object":"objects/hash_unmapped",
        "algorithm":component("algorithm", &ALGORITHMS),
        "encoding":component("encoding", &ENCODINGS),
        "serialization":component("serialization", &SERIALIZATIONS),
        "meaning":"Reported fingerprint of the original event, without recomputing or certifying integrity."
    })
}

fn fixture() -> Result<Fixture, Error> {
    let f = Fixture::new()?;
    let mut manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    let mut catalogue =
        ecspect_core::evaluate(&f.0.join("correspondences/catalogue_manifest.ncl"), None)?;
    for (id, file) in [
        ("hash_metadata", "hash-metadata.ncl"),
        ("hash_unmapped", "hash-unmapped.ncl"),
    ] {
        manifest["entries"]
            .as_array_mut()
            .ok_or("manifest entries")?
            .push(json!({
                "id":format!("objects/{id}"),"kind":"extension_object","module":file
            }));
        catalogue["entries"]
            .as_array_mut()
            .ok_or("catalogue entries")?
            .push(json!({"yaml":id,"entry":file}));
    }
    f.write("catalogue/manifest.ncl", &manifest)?;
    f.write("correspondences/catalogue_manifest.ncl", &catalogue)?;
    let mut metadata = Vec::new();
    let mut fallback = Vec::new();
    let mut fields = serde_json::Map::new();
    fields.insert("event.hash".into(), json!({"cardinality":"scalar"}));
    for (stem, values) in [
        ("algorithm", ALGORITHMS.as_slice()),
        ("encoding", ENCODINGS.as_slice()),
        ("serialization", SERIALIZATIONS.as_slice()),
    ] {
        let path = format!("ecspect.target.event.hash_{stem}");
        metadata.push(json!({"path":path,"type":"keyword","allowed_values":values}));
        fields.insert(path, json!({"cardinality":"scalar"}));
        for (suffix, kind) in [("label", "wildcard"), ("code", "long")] {
            let path = format!("event.ecspect.hash_unmapped.{stem}_{suffix}");
            fallback.push(json!({"path":path,"type":kind}));
            fields.insert(path, json!({"cardinality":"scalar"}));
        }
    }
    f.write("catalogue/hash-metadata.ncl", &json!({"name":"hash_metadata","instantiated_as":"event","roles":["target"],"fields":metadata}))?;
    f.write("catalogue/hash-unmapped.ncl", &json!({"name":"hash_unmapped","instantiated_as":"hash_unmapped","roles":["target"],"fields":fallback}))?;
    for name in ["auth", "raw"] {
        let path = format!("catalogue/{name}.ncl");
        let mut definition = ecspect_core::evaluate(&f.0.join(&path), None)?;
        definition["schema"]["fields"]
            .as_object_mut()
            .ok_or("fixture fields")?
            .extend(fields.clone());
        f.write(&path, &definition)?;
    }
    let mut specification =
        ecspect_core::evaluate(&f.0.join("correspondences/native/ecs.ncl"), None)?;
    specification["id"] = json!("ocsf.authentication.fingerprint.fixture");
    specification["rules"] = json!([rule()]);
    f.write("correspondences/native/fingerprint.ncl", &specification)?;
    let mut registry =
        ecspect_core::evaluate(&f.0.join("correspondences/native/manifest.ncl"), None)?;
    registry["entries"]
        .as_array_mut()
        .ok_or("fixture registry")?
        .push(json!({"id":"ocsf.authentication.fingerprint.fixture","file":"fingerprint.ncl"}));
    f.write("correspondences/native/manifest.ncl", &registry)?;
    Ok(f)
}

#[test]
fn fingerprint_worker_keeps_all_eight_meanings_in_single_and_batch_preparation() -> Result<(), Error>
{
    let f = fixture()?;
    let ids = [
        "ocsf.authentication.ecs_status",
        "ocsf.authentication.native_status",
        "ocsf.authentication.fingerprint.fixture",
    ];
    let batch = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-native-prepare-batch")
        .arg(&f.0)
        .args(ids)
        .output()?;
    assert!(
        batch.status.success(),
        "{}",
        String::from_utf8_lossy(&batch.stderr)
    );
    let receipts: Vec<Value> = serde_json::from_slice(&batch.stdout)?;
    assert_eq!(receipts.len(), 3);
    for (id, receipt) in ids.iter().zip(&receipts) {
        let single = Command::new(env!("CARGO_BIN_EXE_ecspect"))
            .arg("crosswalk-native-prepare")
            .arg(&f.0)
            .arg(id)
            .output()?;
        assert!(
            single.status.success(),
            "{}",
            String::from_utf8_lossy(&single.stderr)
        );
        assert_eq!(serde_json::from_slice::<Value>(&single.stdout)?, *receipt);
    }
    let meanings = receipts[2]["source_descriptions"]
        .as_object()
        .ok_or("source meanings")?;
    assert_eq!(
        meanings.len(),
        8,
        "root and all seven members need their native meanings"
    );
    for path in [
        "raw_data_hash",
        "raw_data_hash.value",
        "raw_data_hash.algorithm_id",
        "raw_data_hash.algorithm",
        "raw_data_hash.encoding_id",
        "raw_data_hash.encoding",
        "raw_data_hash.serialization_id",
        "raw_data_hash.serialization",
    ] {
        assert!(
            meanings
                .get(path)
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty()),
            "missing {path}"
        );
    }
    assert_eq!(
        meanings["raw_data_hash.algorithm_id"],
        "The identifier of the normalized algorithm or scheme, which was used to create the fingerprint."
    );
    Ok(())
}

#[test]
fn fingerprint_csv_distinguishes_the_parent_relation_and_ten_leaf_projections() -> Result<(), Error>
{
    let f = fixture()?;
    let audit = f.0.join("audit");
    let output = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .arg("crosswalk-audit")
        .arg(&f.0)
        .arg(&audit)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(audit.join("fields.json"))?)?;
    let rows: Vec<_> = rows
        .iter()
        .filter(|r| r["group"] == "native:ocsf.authentication.fingerprint.fixture")
        .collect();
    assert_eq!(rows.len(), 11);
    let parent = rows
        .iter()
        .find(|r| r["source"] == "class:authentication.raw_data_hash")
        .ok_or("parent relation missing")?;
    assert_eq!(
        parent["canonical"],
        "classes.authentication.attributes.raw_data_hash"
    );
    let predicate = &parent["target_context"]["source_predicate"];
    assert_eq!(predicate["role"], "object_conversion");
    assert_eq!(predicate["unknown_members"], "refused");
    assert_eq!(predicate["integrity_verified"], false);
    for row in &rows {
        assert_eq!(row["semantic_equivalence"], "not_certified");
        assert!(
            row["target_context"]["source_description"]
                .as_str()
                .is_some_and(|s| !s.is_empty())
        );
        let target = row["target"].as_str().ok_or("target path")?;
        if target == "event.hash" {
            assert_eq!(row["nickel_definitions"], json!([]));
            assert_eq!(
                row["target_context"]["ecs_reference"]["field"],
                "event.hash"
            );
        } else if target.starts_with("ecspect.target.event.") {
            assert_eq!(row["nickel_definitions"], json!(["hash-metadata.ncl"]));
        } else {
            assert_eq!(row["nickel_definitions"], json!(["hash-unmapped.ncl"]));
            assert_eq!(
                row["target_type"],
                if target.ends_with("_label") {
                    "wildcard"
                } else {
                    "long"
                }
            );
        }
    }
    let known = rows
        .iter()
        .find(|r| r["target"] == "ecspect.target.event.hash_algorithm")
        .ok_or("known branch")?;
    assert_eq!(
        known["source"],
        "class:authentication.raw_data_hash.algorithm_id"
    );
    assert_eq!(
        known["canonical"],
        "objects.fingerprint.attributes.algorithm_id"
    );
    assert_eq!(
        known["source_resolution"]["owners"],
        json!([["classes", "authentication"], ["objects", "fingerprint"]])
    );
    assert_eq!(known["source_resolution"]["arrays"], json!([]));
    assert_eq!(
        known["target_context"]["source_enum"]["5"]["caption"],
        "CTPH"
    );
    for (stem, missing_id) in [
        ("algorithm", "refused"),
        ("encoding", "label_only"),
        ("serialization", "label_only"),
    ] {
        let code_path = format!("event.ecspect.hash_unmapped.{stem}_code");
        let code = rows
            .iter()
            .find(|r| r["target"] == code_path)
            .ok_or("code fallback missing")?;
        assert_eq!(
            code["target_context"]["source_predicate"]["in"],
            json!([0, 99])
        );
        let label_path = format!("event.ecspect.hash_unmapped.{stem}_label");
        let label = rows
            .iter()
            .find(|r| r["target"] == label_path)
            .ok_or("observed label missing")?;
        assert_eq!(
            label["target_context"]["source_predicate"]["missing_id"],
            missing_id
        );
        assert_eq!(
            label["target_context"]["source_predicate"]["id_inferred"],
            false
        );
    }
    let value = rows
        .iter()
        .find(|r| r["source"] == "class:authentication.raw_data_hash.value")
        .ok_or("value projection missing")?;
    assert_eq!(
        value["target_context"]["source_predicate"]["required_when_parent_present"],
        true
    );
    assert_eq!(
        value["target_context"]["source_predicate"]["integrity_verified"],
        false
    );
    assert_eq!(
        predicate["targets"]
            .as_array()
            .ok_or("object destinations")?
            .len(),
        10
    );
    let csv = fs::read_to_string(audit.join("field-correspondences.csv"))?;
    for text in [
        "object_conversion",
        "raw_data_hash.value",
        "raw_data_hash.serialization",
        "integrity_verified",
        "not_certified",
    ] {
        assert!(csv.contains(text), "missing CSV content: {text}");
    }
    let site = f.0.join("site");
    site_export::export(&f.0, &audit, &site)?;
    let targets = fs::read_to_string(site.join("knowledge/targets.md"))?;
    assert!(targets.contains("event.hash") && targets.contains("ECS 9.5.0"));
    Ok(())
}

#[test]
fn fingerprint_caption_substitution_under_the_old_pin_refuses_preparation() -> Result<(), Error> {
    let f = fixture()?;
    let invoke = || {
        Command::new(env!("CARGO_BIN_EXE_ecspect"))
            .arg("crosswalk-native-prepare")
            .arg(&f.0)
            .arg("ocsf.authentication.fingerprint.fixture")
            .output()
    };
    let before = invoke()?;
    assert!(
        before.status.success(),
        "{}",
        String::from_utf8_lossy(&before.stderr)
    );
    let source_path = f.0.join("reference/ocsf/1.9.0.ncl");
    let source = fs::read_to_string(&source_path)?;
    assert!(source.contains("CTPH"));
    fs::write(&source_path, source.replacen("CTPH", "FAKE", 1))?;
    let after = invoke()?;
    assert!(!after.status.success() && after.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&after.stderr).contains("pinned content"),
        "{}",
        String::from_utf8_lossy(&after.stderr)
    );
    Ok(())
}
