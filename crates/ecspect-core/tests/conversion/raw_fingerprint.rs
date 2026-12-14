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

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    spec["rules"] = json!([rule()]);
    let entries = json!([
        {"id":"events/auth","kind":"event","module":"auth.ncl"},
        {"id":"events/session","kind":"event","module":"session.ncl"},
        {"id":"profiles/flags","kind":"profile","module":"flags.ncl"},
        {"id":"objects/flags","kind":"extension_object","module":"object.ncl"},
        {"id":"records/raw","kind":"record","module":"raw.ncl"},
        {"id":"objects/hash_metadata","kind":"extension_object","module":"hash-metadata.ncl"},
        {"id":"objects/hash_unmapped","kind":"extension_object","module":"hash-unmapped.ncl"}
    ]);
    fs::write(
        f.0.join("catalogue/manifest.ncl"),
        nickel(&json!({
            "format_version":1,"ecs_version":"9.5.0","entries":entries
        }))?,
    )?;
    let mut metadata = Vec::new();
    let mut fallback = Vec::new();
    let mut fields = serde_json::Map::new();
    for (_, field) in FLAGS {
        fields.insert(
            format!("event.ecspect.authentication.{field}"),
            json!({"cardinality":"scalar"}),
        );
    }
    fields.insert("event.hash".into(), json!({"cardinality":"scalar"}));
    for (stem, values) in [
        ("algorithm", ALGORITHMS.as_slice()),
        ("encoding", ENCODINGS.as_slice()),
        ("serialization", SERIALIZATIONS.as_slice()),
    ] {
        let normalized = format!("ecspect.target.event.hash_{stem}");
        metadata.push(json!({"path":normalized,"type":"keyword","allowed_values":values}));
        fields.insert(normalized, json!({"cardinality":"scalar"}));
        for (suffix, kind) in [("code", "long"), ("label", "wildcard")] {
            let path = format!("event.ecspect.hash_unmapped.{stem}_{suffix}");
            fallback.push(json!({"path":path,"type":kind}));
            fields.insert(path, json!({"cardinality":"scalar"}));
        }
    }
    fs::write(
        f.0.join("catalogue/hash-metadata.ncl"),
        nickel(&json!({
            "name":"hash_metadata","instantiated_as":"event","roles":["target"],"fields":metadata
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/hash-unmapped.ncl"),
        nickel(&json!({
            "name":"hash_unmapped","instantiated_as":"hash_unmapped","roles":["target"],"fields":fallback
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"flags","classes":["authentication","session"],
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
    Ok((f, spec))
}

#[test]
fn fingerprint_projects_value_and_all_metadata_on_every_route() -> Result<(), Error> {
    let parsed = serde_json::from_value::<ecspect_core::conversion::Rule>(rule());
    assert!(
        parsed.is_ok(),
        "native raw fingerprint operation is unavailable: {parsed:?}"
    );
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let raw = json!({"class_uid":3002,"activity_id":activity,"raw_data_hash":{
            "value":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            "algorithm_id":3,"algorithm":"SHA-256",
            "encoding_id":2,"encoding":"Base64",
            "serialization_id":2,"serialization":"JCS"
        }});
        let ctx = context(activity);
        let mut expected = ctx.clone();
        expected["event"] = json!({
            "hash":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            "ecspect":{"hash_unmapped":{
                "algorithm_label":"SHA-256","encoding_label":"Base64","serialization_label":"JCS"
            }}
        });
        expected["ecspect"]["target"]["event"] = json!({
            "hash_algorithm":"sha256","hash_encoding":"base64","hash_serialization":"jcs"
        });
        temporal::candidate(&plan, &raw, &ctx, &expected)?;
        temporal::candidate(&plan, &raw, &expected, &expected)?;
        temporal::candidate(
            &plan,
            &json!({"class_uid":3002,"activity_id":activity}),
            &ctx,
            &ctx,
        )?;
    }
    Ok(())
}

#[test]
fn fingerprint_unknown_other_and_optional_labels_preserve_reported_facts() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = context(1);
    for (source, event) in [
        (
            json!({"value":"opaque/nonhex","algorithm_id":0}),
            json!({"hash":"opaque/nonhex","ecspect":{"hash_unmapped":{"algorithm_code":0}}}),
        ),
        (
            json!({"value":"opaque/nonhex","algorithm_id":99}),
            json!({"hash":"opaque/nonhex","ecspect":{"hash_unmapped":{"algorithm_code":99}}}),
        ),
        (
            json!({"value":"opaque/nonhex","algorithm_id":99,"algorithm":"VendorFP",
                "encoding_id":99,"encoding":"VendorEncoding","serialization_id":99,"serialization":"VendorSerialization"}),
            json!({"hash":"opaque/nonhex","ecspect":{"hash_unmapped":{
                "algorithm_code":99,"algorithm_label":"VendorFP","encoding_code":99,
                "encoding_label":"VendorEncoding","serialization_code":99,"serialization_label":"VendorSerialization"}}}),
        ),
    ] {
        let raw = json!({"class_uid":3002,"activity_id":1,"raw_data_hash":source});
        let mut expected = ctx.clone();
        expected["event"] = event;
        temporal::candidate(&plan, &raw, &ctx, &expected)?;
    }
    Ok(())
}

#[test]
fn fingerprint_invalid_members_name_the_source_path_without_leaking_values() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(1))?;
    for (fingerprint, path) in [
        (json!(null), "raw_data_hash"),
        (json!([]), "raw_data_hash"),
        (json!("private-value"), "raw_data_hash"),
        (json!({"value":42,"algorithm_id":3}), "raw_data_hash.value"),
        (
            json!({"value":"private-value","algorithm_id":-1}),
            "raw_data_hash.algorithm_id",
        ),
        (
            json!({"value":"private-value","algorithm_id":3.5}),
            "raw_data_hash.algorithm_id",
        ),
        (
            json!({"value":"private-value","algorithm_id":3,"encoding_id":4}),
            "raw_data_hash.encoding_id",
        ),
        (
            json!({"value":"private-value","algorithm_id":3,"serialization_id":9}),
            "raw_data_hash.serialization_id",
        ),
        (json!({}), "raw_data_hash.value"),
        (
            json!({"value":"private-value"}),
            "raw_data_hash.algorithm_id",
        ),
        (
            json!({"value":"private-value","algorithm_id":21}),
            "raw_data_hash.algorithm_id",
        ),
        (
            json!({"value":"private-value","algorithm_id":3,"algorithm":"private-label"}),
            "raw_data_hash.algorithm",
        ),
        (
            json!({"value":"private-value","algorithm_id":3,"encoding_id":true}),
            "raw_data_hash.encoding_id",
        ),
        (
            json!({"value":"private-value","algorithm_id":3,"serialization":false}),
            "raw_data_hash.serialization",
        ),
        (
            json!({"value":"private-value","algorithm_id":3,"private-member":"private-extra"}),
            "raw_data_hash",
        ),
    ] {
        let raw = serde_json::to_vec(
            &json!({"class_uid":3002,"activity_id":1,"raw_data_hash":fingerprint}),
        )?;
        let result = plan.project(&raw, &ctx)?;
        assert!(result.candidate.is_none());
        assert_eq!(result.original, raw);
        assert_eq!(result.context, ctx);
        let report = serde_json::to_value(&result.report)?;
        assert_eq!(report["refusal"], "source_value");
        assert_eq!(report["refused_source_path"], path);
        assert!(!serde_json::to_string(&report)?.contains("private-"));
    }
    Ok(())
}

#[test]
fn fingerprint_late_conflict_never_exposes_a_partial_candidate() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let raw = br#"{"class_uid":3002,"activity_id":1,"raw_data_hash":{"value":"reported","algorithm_id":3,"serialization_id":2,"serialization":"JCS"}}"#;
    let mut ctx = context(1);
    ctx["event"]["ecspect"]["hash_unmapped"]["serialization_label"] = json!("incompatible");
    temporal::refusal(&plan, raw, &serde_json::to_vec(&ctx)?, "target_conflict")?;
    let mut ctx = context(1);
    ctx["event"]["hash"] = json!("source-less");
    temporal::refusal(
        &plan,
        br#"{"class_uid":3002,"activity_id":1}"#,
        &serde_json::to_vec(&ctx)?,
        "target_without_source",
    )?;
    Ok(())
}

#[test]
fn fingerprint_preparation_refuses_wrong_owners_vocabulary_and_cardinality() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    for (path, value) in [
        ("metadata_object", json!("objects/hash_unmapped")),
        ("unmapped_object", json!("objects/hash_metadata")),
        ("source_object", json!("file")),
        ("source_field", json!("file")),
        ("target_path", json!("file.hash.sha256")),
    ] {
        let mut altered = spec.clone();
        altered["rules"][0][path] = value;
        assert!(f.compile(&altered).is_err(), "accepted invalid {path}");
    }
    let mut altered = spec.clone();
    altered["rules"][0]["algorithm"]["known_values"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("missing fixture enumeration".into()))?
        .pop();
    assert!(f.compile(&altered).is_err(), "incomplete enum admitted");
    let mut altered = spec.clone();
    altered["rules"][0]["encoding"]["target_label_path"] =
        json!("event.ecspect.hash_unmapped.algorithm_label");
    assert!(
        f.compile(&altered).is_err(),
        "duplicate destination admitted"
    );
    let path = f.0.join("catalogue/flags.ncl");
    let original = fs::read_to_string(&path)?;
    fs::write(&path, original.replace("\"scalar\"", "\"array\""))?;
    assert!(f.compile(&spec).is_err(), "array targets admitted");
    Ok(())
}

#[test]
fn fingerprint_exact_ids_and_independent_numbers_keep_their_values() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = br#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"alice"},"service":{"name":"svc"},"event":{"sequence":9007199254740993}}"#;
    let raw = br#"{"class_uid":3002,"activity_id":1,"raw_data_hash":{"value":"reported","algorithm_id":3e0,"encoding_id":9.9e1}}"#;
    let projected = plan.project(raw, ctx)?;
    assert_eq!(projected.original, raw);
    assert_eq!(projected.context, ctx);
    let candidate = projected.candidate.ok_or_else(|| {
        Error::Invalid(format!(
            "unexpected refusal: {:?}",
            projected.report.refusal
        ))
    })?;
    assert!(candidate.contains("9007199254740993"));
    let output: Value = serde_json::from_str(&candidate)?;
    assert_eq!(
        output["ecspect"]["target"]["event"]["hash_algorithm"],
        "sha256"
    );
    let exact = ecspect_core::raw_document::RawDocument::parse(candidate.as_bytes())?;
    let code = exact
        .root()
        .get("event")
        .and_then(|n| n.get("ecspect"))
        .and_then(|n| n.get("hash_unmapped"))
        .and_then(|n| n.get("encoding_code"));
    assert_eq!(
        code.and_then(|n| n.number()).and_then(|n| n.as_i64()),
        Some(99)
    );
    assert!(
        candidate.contains("9.9e1"),
        "original numeric token was rewritten"
    );
    Ok(())
}

#[test]
fn fingerprint_declared_array_ancestors_are_not_scalar_prefixes() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    for shape in ["array", "scalar_or_array"] {
        fs::write(
            f.0.join("catalogue/flags.ncl"),
            nickel(&json!({
                "name":"flags","classes":["authentication","session"],
                "requirements":{"format_version":1,"domain":"identity"},
                "schema":{"format_version":1,"fields":{
                    "event":{"cardinality":shape,"fields":{
                        "hash":{"cardinality":"scalar"},
                        "ecspect.hash_unmapped":{"cardinality":"scalar","fields":{
                            "algorithm_code":{"cardinality":"scalar"},"algorithm_label":{"cardinality":"scalar"},
                            "encoding_code":{"cardinality":"scalar"},"encoding_label":{"cardinality":"scalar"},
                            "serialization_code":{"cardinality":"scalar"},"serialization_label":{"cardinality":"scalar"}
                        }}
                    }},
                    "ecspect.target.event.hash_algorithm":{"cardinality":"scalar"},
                    "ecspect.target.event.hash_encoding":{"cardinality":"scalar"},
                    "ecspect.target.event.hash_serialization":{"cardinality":"scalar"}
                }}
            }))?,
        )?;
        let Err(error) = f.compile(&spec) else {
            return Err(Error::Invalid(format!(
                "accepted declared {shape} ancestor"
            )));
        };
        assert!(
            error
                .to_string()
                .contains("fingerprint targets require scalar parents"),
            "unrelated refusal: {error}"
        );
    }
    Ok(())
}

#[test]
fn fingerprint_refusals_keep_rule_order_and_discard_earlier_edits() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    let earlier = f.spec()?["rules"][0].clone();
    let source_field = earlier["source_field"]
        .as_str()
        .ok_or_else(|| Error::Invalid("missing fixture source".into()))?;
    let target_leaf = earlier["target_path"]
        .as_str()
        .and_then(|s| s.rsplit('.').next())
        .ok_or_else(|| Error::Invalid("missing fixture target".into()))?;
    spec["rules"] = json!([earlier, rule()]);
    let plan = f.compile(&spec)?;
    let raw = serde_json::to_vec(&json!({"class_uid":3002,"activity_id":1,source_field:true,
        "raw_data_hash":{"value":"reported","algorithm_id":3,"encoding_id":-1}}))?;
    let ctx = serde_json::to_vec(&context(1))?;
    let result = plan.project(&raw, &ctx)?;
    assert!(result.candidate.is_none());
    assert_eq!(result.original, raw);
    assert_eq!(result.context, ctx);
    let report = serde_json::to_value(&result.report)?;
    assert_eq!(report["refused_rule"], 1);
    assert_eq!(report["refused_source_path"], "raw_data_hash.encoding_id");
    let mut ctx = context(1);
    ctx["event"]["ecspect"]["authentication"][target_leaf] = json!(false);
    let ctx = serde_json::to_vec(&ctx)?;
    let result = plan.project(&raw, &ctx)?;
    assert!(result.candidate.is_none());
    assert_eq!(result.original, raw);
    assert_eq!(result.context, ctx);
    let report = serde_json::to_value(&result.report)?;
    assert_eq!(report["refused_rule"], 0);
    assert_eq!(report["refusal"], "target_conflict");
    assert!(report.get("refused_source_path").is_none());
    Ok(())
}

#[test]
fn fingerprint_ctph_caption_maps_to_ssdeep_and_label_alone_infers_no_id() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = context(1);
    let raw = json!({"class_uid":3002,"activity_id":1,"raw_data_hash":{
        "value":"","algorithm_id":5,"algorithm":"CTPH","encoding":"Base64"
    }});
    let mut expected = ctx.clone();
    expected["event"] = json!({"hash":"","ecspect":{"hash_unmapped":{"algorithm_label":"CTPH","encoding_label":"Base64"}}});
    expected["ecspect"]["target"]["event"] = json!({"hash_algorithm":"ssdeep"});
    temporal::candidate(&plan, &raw, &ctx, &expected)?;
    Ok(())
}
