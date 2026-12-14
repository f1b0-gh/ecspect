//! Independent raw/expected witnesses on every maintained source activity.
use crate::{Error, catalogue::Catalogue, conversion::registry, snapshot};
use serde_json::{Value, json};
use std::{collections::BTreeSet, env, fs, path::PathBuf};

const ALGORITHMS: [(&str, &str); 20] = [
    ("MD5", "md5"),
    ("SHA-1", "sha1"),
    ("SHA-256", "sha256"),
    ("SHA-512", "sha512"),
    ("CTPH", "ssdeep"),
    ("TLSH", "tlsh"),
    ("quickXorHash", "quickxorhash"),
    ("SHA-224", "sha224"),
    ("SHA-384", "sha384"),
    ("SHA-512/224", "sha512_224"),
    ("SHA-512/256", "sha512_256"),
    ("SHA3-224", "sha3_224"),
    ("SHA3-256", "sha3_256"),
    ("SHA3-384", "sha3_384"),
    ("SHA3-512", "sha3_512"),
    ("xxHash H3 64-bit", "xxh3_64"),
    ("xxHash H3 128-bit", "xxh3_128"),
    ("Imphash", "imphash"),
    ("NPF", "npf"),
    ("HASSH", "hassh"),
];
const ENCODINGS: [(&str, &str); 3] = [
    ("Hex", "hex"),
    ("Base64", "base64"),
    ("Base64URL", "base64url"),
];
const SERIALIZATIONS: [(&str, &str); 8] = [
    ("Flat", "flat"),
    ("JCS", "jcs"),
    ("JWS", "jws"),
    ("COSE", "cose"),
    ("DSSE", "dsse"),
    ("Authenticode", "authenticode"),
    ("Code Signing", "code_signing"),
    ("App Package", "app_package"),
];

fn set(document: &mut Value, path: &str, value: Value) -> Result<(), Error> {
    let mut current = document;
    let mut parts = path.split('.').peekable();
    while let Some(part) = parts.next() {
        let object = current
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture object parent".into()))?;
        if parts.peek().is_none() {
            object.insert(part.into(), value);
            return Ok(());
        }
        current = object.entry(part).or_insert_with(|| json!({}));
    }
    Err(Error::Invalid("empty fixture path".into()))
}

struct Accepted {
    source: Option<Value>,
    fields: Vec<(String, Value)>,
}
fn minimum() -> Accepted {
    Accepted {
        source: Some(json!({"value":"reported-value", "algorithm_id":3})),
        fields: vec![
            ("event.hash".into(), json!("reported-value")),
            (
                "ecspect.target.event.hash_algorithm".into(),
                json!("sha256"),
            ),
        ],
    }
}
fn positive_cases() -> Vec<Accepted> {
    let mut cases = vec![
        Accepted {
            source: None,
            fields: vec![],
        },
        minimum(),
    ];
    for (stem, values) in [
        ("algorithm", ALGORITHMS.as_slice()),
        ("encoding", ENCODINGS.as_slice()),
        ("serialization", SERIALIZATIONS.as_slice()),
    ] {
        let target = format!("ecspect.target.event.hash_{stem}");
        let label_target = format!("event.ecspect.hash_unmapped.{stem}_label");
        let code_target = format!("event.ecspect.hash_unmapped.{stem}_code");
        for (i, (caption, value)) in values.iter().enumerate() {
            let mut case = minimum();
            if let Some(source) = case.source.as_mut() {
                source[format!("{stem}_id")] = json!(i + 1);
                source[stem] = json!(caption);
            }
            case.fields.retain(|(path, _)| path != &target);
            case.fields.push((target.clone(), json!(value)));
            case.fields.push((label_target.clone(), json!(caption)));
            cases.push(case);
        }
        for (id, label) in [(0, "Unknown"), (99, "source-specific scheme")] {
            for with_label in [false, true] {
                let mut case = minimum();
                if let Some(source) = case.source.as_mut() {
                    source[format!("{stem}_id")] = json!(id);
                    if with_label {
                        source[stem] = json!(label);
                    }
                }
                case.fields.retain(|(path, _)| path != &target);
                case.fields.push((code_target.clone(), json!(id)));
                if with_label {
                    case.fields.push((label_target.clone(), json!(label)));
                }
                cases.push(case);
            }
        }
        if stem != "algorithm" {
            let mut case = minimum();
            if let Some(source) = case.source.as_mut() {
                source[stem] = json!("unclassified source label");
            }
            case.fields
                .push((label_target, json!("unclassified source label")));
            cases.push(case);
        }
    }
    let mut empty = minimum();
    if let Some(source) = empty.source.as_mut() {
        source["value"] = json!("");
    }
    empty.fields[0].1 = json!("");
    cases.push(empty);
    cases.push(Accepted {
        source: Some(json!({"value":"reported-value", "algorithm_id":3, "algorithm":"SHA-256", "encoding_id":2, "encoding":"Base64", "serialization_id":2, "serialization":"JCS"})),
        fields: vec![
            ("event.hash".into(),json!("reported-value")),
            ("ecspect.target.event.hash_algorithm".into(),json!("sha256")),
            ("ecspect.target.event.hash_encoding".into(),json!("base64")),
            ("ecspect.target.event.hash_serialization".into(),json!("jcs")),
            ("event.ecspect.hash_unmapped.algorithm_label".into(),json!("SHA-256")),
            ("event.ecspect.hash_unmapped.encoding_label".into(),json!("Base64")),
            ("event.ecspect.hash_unmapped.serialization_label".into(),json!("JCS")),
        ],
    });
    let mut other = Accepted {
        source: Some(json!({"value":"reported-value"})),
        fields: vec![("event.hash".into(), json!("reported-value"))],
    };
    for stem in ["algorithm", "encoding", "serialization"] {
        if let Some(source) = other.source.as_mut() {
            source[format!("{stem}_id")] = json!(99);
            source[stem] = json!("source-specific scheme");
        }
        other.fields.push((
            format!("event.ecspect.hash_unmapped.{stem}_code"),
            json!(99),
        ));
        other.fields.push((
            format!("event.ecspect.hash_unmapped.{stem}_label"),
            json!("source-specific scheme"),
        ));
    }
    cases.push(other);
    cases
}
fn negative_cases() -> Vec<Value> {
    let mut cases = vec![
        Value::Null,
        json!([]),
        json!("scalar"),
        json!({}),
        json!({"value":"value"}),
        json!({"algorithm_id":3}),
        json!({"value":12,"algorithm_id":3}),
        json!({"value":"value","algorithm":"SHA-256"}),
        json!({"value":"value","algorithm_id":3,"unexpected":"preserve this raw"}),
    ];
    for stem in ["algorithm", "encoding", "serialization"] {
        for value in [
            Value::Null,
            json!(-1),
            json!(1.5),
            json!(true),
            json!("3"),
            json!(98),
        ] {
            let mut source = json!({"value":"value","algorithm_id":3});
            source[format!("{stem}_id")] = value;
            cases.push(source);
        }
        for label in [Value::Null, json!(4), json!("wrong caption")] {
            let mut source = json!({"value":"value","algorithm_id":3});
            source[format!("{stem}_id")] = json!(1);
            source[stem] = label;
            cases.push(source);
        }
    }
    cases
}

#[test]
#[ignore = "maintained fingerprint family; explicit independent contexts and selected bindings required"]
fn maintained_fingerprint_routes_preserve_independent_contexts() -> Result<(), Error> {
    let required = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .ok_or_else(|| Error::Invalid(format!("{name} required")))
    };
    let root = required("ECSPECT_FINGERPRINT_ROOT")?;
    let inputs: Value =
        serde_json::from_slice(&fs::read(required("ECSPECT_FINGERPRINT_CONTEXTS")?)?)?;
    assert_eq!(
        inputs["archive_sha256"],
        "fac92002857852eea49b431d3d40e786d4b177ead60f22c88c8884859ad5ec3c"
    );
    let selected = env::var("ECSPECT_FINGERPRINT_BINDINGS")
        .map_err(|_| Error::Invalid("selected bindings required".into()))?;
    let ids: Vec<_> = selected.split(',').collect();
    assert!(!ids.is_empty() && ids.len() <= 4);
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
    let families = inputs["families"]
        .as_array()
        .ok_or_else(|| Error::Invalid("context families".into()))?;
    assert_eq!(families.len(), 92);
    let before = snapshot::capture(&root)?;
    let plans = registry::load_many(&Catalogue::load(&root)?, &ids)?;
    let accepted = positive_cases();
    let refused = negative_cases();
    assert_eq!(accepted.len(), 50);
    assert_eq!(refused.len(), 36);
    let mut reports = Vec::new();
    for (id, plan) in ids.iter().zip(plans) {
        let matches: Vec<_> = families.iter().filter(|f| f["id"] == *id).collect();
        assert_eq!(matches.len(), 1);
        let fixture = matches[0];
        assert_eq!(
            serde_json::to_value(&plan.identity().source)?,
            fixture["source"]
        );
        assert_eq!(plan.identity().catalogue_sha256, before.sha256);
        let routes = fixture["routes"]
            .as_array()
            .ok_or_else(|| Error::Invalid("fixture routes".into()))?;
        let actual: BTreeSet<_> = plan
            .routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect();
        let expected: BTreeSet<_> = routes
            .iter()
            .map(|r| {
                r["activity"]
                    .as_u64()
                    .ok_or_else(|| Error::Invalid("activity".into()))
            })
            .collect::<Result<_, _>>()?;
        assert_eq!(actual, expected);
        assert_eq!(expected.len(), routes.len());
        let mut observations = Vec::new();
        for route in routes {
            let context = serde_json::to_vec(&route["context"])?;
            for (index, case) in accepted.iter().enumerate() {
                let mut source = json!({"class_uid":plan.identity().source.class_uid,"activity_id":route["activity"]});
                if let Some(value) = &case.source {
                    source["raw_data_hash"] = value.clone();
                }
                let raw = serde_json::to_vec(&source)?;
                let result = plan.project(&raw, &context)?;
                let mut expected = route["context"].clone();
                for (path, value) in &case.fields {
                    set(&mut expected, path, value.clone())?;
                }
                assert_eq!(result.original, raw);
                assert_eq!(result.context, context);
                assert!(!result.report.complete_source_conversion);
                assert!(
                    result.report.refusal.is_none(),
                    "{id} activity {} case {index}: {:?}",
                    route["activity"],
                    result.report.refusal
                );
                let candidate = result
                    .candidate
                    .as_deref()
                    .ok_or_else(|| Error::Invalid("missing accepted candidate".into()))?;
                assert_eq!(
                    serde_json::from_str::<Value>(candidate)?,
                    expected,
                    "{id} case {index}"
                );
                let again = plan.project(&raw, candidate.as_bytes())?;
                assert!(again.report.refusal.is_none());
                assert_eq!(again.candidate.as_deref(), Some(candidate));
            }
            for (index, case) in refused.iter().enumerate() {
                let raw = serde_json::to_vec(
                    &json!({"class_uid":plan.identity().source.class_uid,"activity_id":route["activity"],"raw_data_hash":case}),
                )?;
                let result = plan.project(&raw, &context)?;
                assert_eq!(result.original, raw);
                assert_eq!(result.context, context);
                assert!(result.candidate.is_none(), "{id} refused case {index}");
                assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
                assert!(!result.report.complete_source_conversion);
            }
            let mut targets = vec![("event.hash".to_owned(), json!("conflict"))];
            for stem in ["algorithm", "encoding", "serialization"] {
                targets.push((
                    format!("ecspect.target.event.hash_{stem}"),
                    json!("conflict"),
                ));
                targets.push((
                    format!("event.ecspect.hash_unmapped.{stem}_label"),
                    json!("conflict"),
                ));
                targets.push((format!("event.ecspect.hash_unmapped.{stem}_code"), json!(0)));
            }
            for (path, value) in &targets {
                let mut conflicting = route["context"].clone();
                set(&mut conflicting, path, value.clone())?;
                let bytes = serde_json::to_vec(&conflicting)?;
                for present in [false, true] {
                    let mut source = json!({"class_uid":plan.identity().source.class_uid,"activity_id":route["activity"]});
                    if present {
                        source["raw_data_hash"] =
                            json!({"value":"reported-value","algorithm_id":3});
                    }
                    let raw = serde_json::to_vec(&source)?;
                    let result = plan.project(&raw, &bytes)?;
                    assert_eq!(result.original, raw);
                    assert_eq!(result.context, bytes);
                    assert!(result.candidate.is_none());
                    let expected = if present
                        && matches!(
                            path.as_str(),
                            "event.hash"
                                | "ecspect.target.event.hash_algorithm"
                                | "event.ecspect.hash_unmapped.algorithm_code"
                        ) {
                        "target_conflict"
                    } else {
                        "target_without_source"
                    };
                    assert_eq!(
                        serde_json::to_value(result.report.refusal)?,
                        expected,
                        "{id} activity {} target {path}",
                        route["activity"]
                    );
                }
            }
            observations.push(json!({"activity":route["activity"],"accepted":accepted.len(),"refused":refused.len()+targets.len()*2,"idempotence_checked":true}));
        }
        reports.push(json!({"identity":plan.identity(),"routes":observations}));
    }
    assert_eq!(snapshot::capture(&root)?, before);
    let report = json!({"complete_campaign_chunk":true,"complete_source_conversion":false,"catalogue_sha256":before.sha256,"families":reports});
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(required("ECSPECT_FINGERPRINT_REPORT")?)?;
    serde_json::to_writer(file, &report)?;
    Ok(())
}

#[test]
fn independent_fingerprint_case_inventory_is_bounded() {
    let accepted = positive_cases();
    let refused = negative_cases();
    assert_eq!((accepted.len(), refused.len()), (50, 36));
    for case in accepted {
        let paths: BTreeSet<_> = case.fields.iter().map(|(path, _)| path).collect();
        assert_eq!(paths.len(), case.fields.len());
        assert!(case.fields.len() <= 10);
        assert_eq!(case.source.is_none(), case.fields.is_empty());
    }
}
