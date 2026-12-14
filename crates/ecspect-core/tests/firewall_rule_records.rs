//! Exact source domains, scoped admission and atomic failures for fresh firewall rules.
use ecspect_core::{
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshLinkedRecordPlan, FreshRecordPreconditions, Refusal},
    raw_document::RawDocument,
    validation::ValidationPlan,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, path::PathBuf};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect()
}

fn inputs() -> Result<(Value, Value, Value, ValidationPlan)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let declaration = ecspect_core::evaluate(
        &root.join("fixtures/conversion/firewall/declaration.ncl"),
        None,
    )?;
    let reference = ecspect_core::evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
    let fixture = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/firewall/fixture.json"),
    )?)?;
    let selection = serde_json::from_value(declaration["routes"][0]["target"].clone())?;
    let native = ValidationPlan::compile(&Catalogue::load(&root)?, &selection)?;
    Ok((
        declaration["fresh_records"]["records"].clone(),
        reference,
        fixture,
        native,
    ))
}

#[test]
fn fresh_integer_admission_retains_source_width_scope_and_writer_boundaries() -> Result<()> {
    let (records, reference, _, native) = inputs()?;
    FreshLinkedRecordPlan::compile(&records, &reference, "user_access", &native)?;
    for (pointer, value) in [
        ("/integers/0/source", json!("name")),
        ("/integers/0/source", json!("parent.duration")),
        ("/integers/0/target", json!("id")),
        ("/integers/0/target", json!("ecspect.firewall")),
        ("/integers/1/source", json!("duration")),
        ("/integers/1/decimal/max_bytes", json!(0)),
        ("/integers/1/decimal/max_bytes", json!(32767)),
        (
            "/integers/1/decimal/target",
            json!("ecspect.firewall.duration_ms"),
        ),
        ("/scope/1", json!("generating_policy")),
        ("/integers", Value::Null),
    ] {
        let mut changed = records.clone();
        *changed.pointer_mut(pointer).ok_or("missing mutation")? = value;
        assert!(
            FreshLinkedRecordPlan::compile(&changed, &reference, "user_access", &native).is_err(),
            "{pointer}"
        );
    }
    // A decimal alternative cannot erase the signed long source domain.
    let mut changed = records.clone();
    changed["integers"][0]["decimal"] =
        json!({"target":"ecspect.firewall.rate_limit_decimal","max_bytes":64});
    changed["integers"].as_array_mut().ok_or("integers")?.pop();
    assert!(FreshLinkedRecordPlan::compile(&changed, &reference, "user_access", &native).is_err());
    let mut changed = records.clone();
    changed["integers"][1]
        .as_object_mut()
        .ok_or("rule")?
        .remove("decimal");
    assert!(FreshLinkedRecordPlan::compile(&changed, &reference, "user_access", &native).is_err());
    for (member, key, value) in [
        ("duration", "type", json!("integer_t")),
        ("rate_limit", "type", json!("long_t")),
        ("duration", "is_array", json!(true)),
        ("duration", "enum", json!({})),
        ("duration", "requirement", Value::Null),
    ] {
        let mut source = reference.clone();
        source["objects"]["firewall_rule"]["attributes"][member][key] = value;
        assert!(
            FreshLinkedRecordPlan::compile(&records, &source, "user_access", &native).is_err(),
            "{member}/{key}"
        );
    }
    Ok(())
}

#[test]
fn fresh_firewall_numbers_arrays_and_references_preserve_exact_values_atomically() -> Result<()> {
    let (records, reference, fixture, native) = inputs()?;
    let plan = FreshLinkedRecordPlan::compile(&records, &reference, "user_access", &native)?;
    let context = serde_json::to_vec(&fixture["context"])?;
    for (member, token, target, expected) in [
        (
            "duration",
            "-9223372036854775808",
            "duration_ms",
            json!(i64::MIN),
        ),
        (
            "duration",
            "9223372036854775807",
            "duration_ms",
            json!(i64::MAX),
        ),
        ("duration", "42.000", "duration_ms", json!(42)),
        (
            "rate_limit",
            "9007199254740993",
            "rate_limit",
            json!(9_007_199_254_740_993_i64),
        ),
        (
            "rate_limit",
            "-9223372036854775808",
            "rate_limit",
            json!(i64::MIN),
        ),
        (
            "rate_limit",
            "9223372036854775807",
            "rate_limit",
            json!(i64::MAX),
        ),
        (
            "rate_limit",
            "9223372036854775808",
            "rate_limit_decimal",
            json!("9223372036854775808"),
        ),
        (
            "rate_limit",
            "-9223372036854775809",
            "rate_limit_decimal",
            json!("-9223372036854775809"),
        ),
        (
            "rate_limit",
            "1e20",
            "rate_limit_decimal",
            json!("100000000000000000000"),
        ),
        ("rate_limit", "-0.0e999", "rate_limit", json!(0)),
    ] {
        let source = format!(
            r#"{{"class_uid":3005,"activity_id":1,"firewall_rule":{{"name":"n","{member}":{token}}}}}"#
        );
        let proof = FreshRecordPreconditions {
            source_sha256: hash(source.as_bytes()),
            context_sha256: hash(&context),
        };
        let result = plan
            .project(source.as_bytes(), &context, &proof)
            .map_err(|e| format!("{member}/{token}: {e:?}"))?;
        let output: Value = serde_json::from_str(&result.candidate)?;
        assert_eq!(output["rule"][0], fixture["context"]["rule"]);
        let fields = &output["rule"][1]["ecspect"]["firewall"];
        assert_eq!(fields[target], expected, "{token}");
        assert_eq!(fields.as_object().ok_or("firewall fields")?.len(), 1);
        assert!(
            result
                .fields
                .iter()
                .any(|f| f.source == format!("/firewall_rule/{member}")
                    && f.target == format!("/rule/1/ecspect/firewall/{target}"))
        );
        assert!(result.unconverted_source_paths.is_empty());
        let retry = plan
            .project(source.as_bytes(), &context, &proof)
            .map_err(|e| format!("retry: {e:?}"))?;
        assert_eq!(
            serde_json::to_value(&retry)?,
            serde_json::to_value(&result)?
        );
    }
    for (member, token) in [
        ("duration", "9223372036854775808"),
        ("duration", "-9223372036854775809"),
        ("duration", "1.5"),
        ("rate_limit", "1.5"),
        ("rate_limit", "null"),
        ("rate_limit", "true"),
        ("rate_limit", "[]"),
        ("duration", r#""123""#),
    ] {
        let source =
            format!(r#"{{"class_uid":3005,"firewall_rule":{{"name":"n","{member}":{token}}}}}"#);
        let proof = FreshRecordPreconditions {
            source_sha256: hash(source.as_bytes()),
            context_sha256: hash(&context),
        };
        assert!(
            matches!(
                plan.project(source.as_bytes(), &context, &proof),
                Err(Refusal::SourceValue)
            ),
            "{member}/{token}"
        );
    }
    let source = br#"{"class_uid":3005,"firewall_rule":{"name":"n","rate_limit":1e32766}}"#;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(source),
        context_sha256: hash(&context),
    };
    assert!(matches!(
        plan.project(source, &context, &proof),
        Err(Refusal::OutputLimit)
    ));
    for details in [json!([]), json!(["a", "b", "a"])] {
        let source = serde_json::to_vec(
            &json!({"class_uid":3005,"firewall_rule":{"name":"n","match_details":details}}),
        )?;
        let proof = FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: hash(&context),
        };
        let result = plan
            .project(&source, &context, &proof)
            .map_err(|e| format!("array: {e:?}"))?;
        let output: Value = serde_json::from_str(&result.candidate)?;
        assert_eq!(
            output["rule"][1]["ecspect"]["firewall"]["match_details"],
            details
        );
    }
    let source = serde_json::to_vec(&fixture["source"])?;
    let wrong = FreshRecordPreconditions {
        source_sha256: "0".repeat(64),
        context_sha256: hash(&context),
    };
    assert!(plan.project(&source, &context, &wrong).is_err());
    let mut existing = fixture["context"].clone();
    existing["rule"] = fixture["expected"]["rule"][1].clone();
    let existing_bytes = serde_json::to_vec(&existing)?;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&existing_bytes),
    };
    let result = plan
        .project(&source, &existing_bytes, &proof)
        .map_err(|e| format!("equal owners: {e:?}"))?;
    let output: Value = serde_json::from_str(&result.candidate)?;
    assert_eq!(output["rule"].as_array().ok_or("rules")?.len(), 2);
    assert_eq!(output["rule"][0], output["rule"][1]);
    assert_eq!(
        output["event"]["ecspect"]["security_control"]["firewall_rule_ref"],
        "/rule/1"
    );
    existing["event"]["ecspect"] = json!({"security_control":{"firewall_rule_ref":"/rule"}});
    let existing = serde_json::to_vec(&existing)?;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&existing),
    };
    assert!(matches!(
        plan.project(&source, &existing, &proof),
        Err(Refusal::TargetConflict)
    ));
    let absent = br#"{"class_uid":3005}"#;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(absent),
        context_sha256: hash(&existing),
    };
    let unchanged = plan
        .project(absent, &existing, &proof)
        .map_err(|e| format!("absence: {e:?}"))?;
    assert_eq!(
        serde_json::from_str::<Value>(&unchanged.candidate)?,
        serde_json::from_slice::<Value>(&existing)?
    );
    Ok(())
}

#[test]
fn complete_firewall_preserves_exact_numbers_and_distinct_rule_owner() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folder = root.join("fixtures/conversion/firewall");
    let fixture: Value = serde_json::from_slice(&fs::read(folder.join("fixture.json"))?)?;
    let declaration = ecspect_core::evaluate(&folder.join("declaration.ncl"), None)?;
    let selection = serde_json::from_value(declaration["routes"][0]["target"].clone())?;
    let catalogue = Catalogue::load(&root)?;
    let native = ValidationPlan::compile(&catalogue, &selection)?;
    let expected = serde_json::to_vec(&fixture["expected"])?;
    let checked = native.validate(&RawDocument::parse(&expected)?);
    assert!(checked.structure_valid(), "expected event: {checked:?}");
    println!("independent_complete_firewall_expected_event_is_native_valid");
    let plan = ConversionPlan::compile(&catalogue, &fs::read(folder.join("declaration.ncl"))?)?;
    let source = serde_json::to_vec(&fixture["source"])?;
    let context = serde_json::to_vec(&fixture["context"])?;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&context),
    };
    let result = plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&proof))?;
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| format!("complete firewall refused: {:?}", result.report.refusal))?;
    assert_eq!(
        serde_json::from_str::<Value>(candidate)?,
        fixture["expected"]
    );
    let fresh = result
        .report
        .fresh_records
        .as_ref()
        .ok_or("missing fresh report")?;
    assert!(fresh.unconverted_source_paths.is_empty());
    for (source, target) in [
        ("duration", "duration_ms"),
        ("rate_limit", "rate_limit_decimal"),
    ] {
        assert!(fresh.fields.iter().any(|field| {
            field.source == format!("/firewall_rule/{source}")
                && field.target == format!("/rule/1/ecspect/firewall/{target}")
        }));
    }
    assert!(
        result
            .report
            .target_validation
            .as_ref()
            .is_some_and(|v| v.structure_valid())
    );
    let retry = plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&proof))?;
    assert_eq!(retry.candidate, result.candidate);
    assert_eq!(
        serde_json::to_value(retry.report)?,
        serde_json::to_value(result.report)?
    );
    Ok(())
}

#[test]
fn identity_decimal_limit_and_foreign_reference_preservation() -> Result<()> {
    let (records, reference, fixture, native) = inputs()?;
    let plan = FreshLinkedRecordPlan::compile(&records, &reference, "user_access", &native)?;
    let context = serde_json::to_vec(&fixture["context"])?;
    for (member, expected_id) in [
        (json!({"name":"only-name"}), Value::Null),
        (json!({"uid":"only-uid"}), json!("only-uid")),
    ] {
        let source = serde_json::to_vec(&json!({"class_uid":3005,"firewall_rule":member}))?;
        let proof = FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: hash(&context),
        };
        let result = plan
            .project(&source, &context, &proof)
            .map_err(|e| format!("identity: {e:?}"))?;
        let candidate: Value = serde_json::from_str(&result.candidate)?;
        assert_eq!(candidate["rule"][1]["id"], expected_id);
        assert_eq!(candidate["rule"][1]["name"], member["name"]);
        assert!(
            candidate["rule"][1]
                .pointer("/ecspect/definition/identity_layout")
                .is_none()
        );
    }
    for member in [
        json!({"name":"n","uid_numeric":1}),
        json!({"name":"n","uid":null}),
        json!({"name":"n","uid":["x"]}),
        json!({"uid":"x","uid_numeric":9223372036854775808u64}),
    ] {
        let source = serde_json::to_vec(&json!({"class_uid":3005,"firewall_rule":member}))?;
        let proof = FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: hash(&context),
        };
        assert!(
            matches!(
                plan.project(&source, &context, &proof),
                Err(Refusal::SourceValue)
            ),
            "{member}"
        );
    }
    // The declared bound counts the sign and all decimal digits after expansion.
    for (token, expected) in [
        ("1e32765", format!("1{}", "0".repeat(32765))),
        ("-1e32764", format!("-1{}", "0".repeat(32764))),
    ] {
        assert_eq!(expected.len(), 32766);
        let source =
            format!(r#"{{"class_uid":3005,"firewall_rule":{{"name":"n","rate_limit":{token}}}}}"#);
        let proof = FreshRecordPreconditions {
            source_sha256: hash(source.as_bytes()),
            context_sha256: hash(&context),
        };
        let result = plan
            .project(source.as_bytes(), &context, &proof)
            .map_err(|e| format!("decimal bound: {e:?}"))?;
        let candidate: Value = serde_json::from_str(&result.candidate)?;
        assert_eq!(
            candidate["rule"][1]["ecspect"]["firewall"]["rate_limit_decimal"],
            expected
        );
    }
    let source = br#"{"class_uid":3005,"firewall_rule":{"name":"n","rate_limit":-1e32765}}"#;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(source),
        context_sha256: hash(&context),
    };
    assert!(matches!(
        plan.project(source, &context, &proof),
        Err(Refusal::OutputLimit)
    ));
    let mut original = fixture["context"].clone();
    original["rule"]["ecspect"] = json!({"analytic":{"context":"generating_policy"}});
    original["event"]["ecspect"] = json!({"security_control":{"policy_ref":"/rule"}});
    let scalar = serde_json::to_vec(&original)?;
    let absent = br#"{"class_uid":3005}"#;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(absent),
        context_sha256: hash(&scalar),
    };
    let result = plan
        .project(absent, &scalar, &proof)
        .map_err(|e| format!("original reference: {e:?}"))?;
    assert_eq!(serde_json::from_str::<Value>(&result.candidate)?, original);
    let source = serde_json::to_vec(&fixture["source"])?;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&scalar),
    };
    assert!(matches!(
        plan.project(&source, &scalar, &proof),
        Err(Refusal::TargetInvalid)
    ));
    original["rule"] = json!([original["rule"].clone()]);
    original["event"]["ecspect"]["security_control"]["policy_ref"] = json!("/rule/0");
    let indexed = serde_json::to_vec(&original)?;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&indexed),
    };
    let result = plan
        .project(&source, &indexed, &proof)
        .map_err(|e| format!("indexed reference: {e:?}"))?;
    let output: Value = serde_json::from_str(&result.candidate)?;
    assert_eq!(output["rule"][0], original["rule"][0]);
    assert_eq!(
        output["event"]["ecspect"]["security_control"]["policy_ref"],
        "/rule/0"
    );
    assert_eq!(
        output["event"]["ecspect"]["security_control"]["firewall_rule_ref"],
        "/rule/1"
    );
    original["event"]["ecspect"]["security_control"]["policy_ref"] = json!("/rule/2");
    let invalid = serde_json::to_vec(&original)?;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&invalid),
    };
    assert!(matches!(
        plan.project(&source, &invalid, &proof),
        Err(Refusal::ContextShape)
    ));
    Ok(())
}

mod decimal_admission {
    //! A prepared decimal branch must fit the complete selected native text domain.
    use ecspect_core::{
        catalogue::Catalogue,
        conversion::FreshLinkedRecordPlan,
        validation::{Selection, ValidationPlan},
    };
    use serde_json::{Value, json};
    use std::{error::Error, fs, path::PathBuf};
    type Result<T> = std::result::Result<T, Box<dyn Error>>;
    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn nickel(value: &Value) -> Result<String> {
        Ok(match value {
            Value::Object(map) => format!(
                "{{{}}}",
                map.iter()
                    .map(|(k, v)| Ok(format!("{}={}", serde_json::to_string(k)?, nickel(v)?)))
                    .collect::<Result<Vec<_>>>()?
                    .join(",")
            ),
            Value::Array(items) => format!(
                "[{}]",
                items
                    .iter()
                    .map(nickel)
                    .collect::<Result<Vec<_>>>()?
                    .join(",")
            ),
            _ => serde_json::to_string(value)?,
        })
    }
    #[test]
    fn fresh_decimal_branch_refuses_narrower_selected_native_domains() -> Result<()> {
        let root =
            std::env::temp_dir().join(format!("ecspect-firewall-decimal-{}", std::process::id()));
        fs::create_dir(&root)?;
        let fixture = Fixture(root);
        fs::create_dir(fixture.0.join("catalogue"))?;
        fs::write(
            fixture.0.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[{id="records/decimal",kind="record",module="record.ncl"},{id="objects/firewall",kind="extension_object",module="object.ncl"},{id="objects/analytic",kind="extension_object",module="analytic.ncl"}]}"#,
        )?;
        fs::write(
            fixture.0.join("catalogue/object.ncl"),
            r#"{name="firewall",instantiated_as="firewall",roles=["target"],state_graph=false,fields=[{path="rule.ecspect.firewall.rate_limit",type="long"},{path="rule.ecspect.firewall.rate_limit_decimal",type="keyword"}]}"#,
        )?;
        fs::write(
            fixture.0.join("catalogue/analytic.ncl"),
            r#"{name="analytic",instantiated_as="analytic",roles=["target"],state_graph=false,fields=[{path="rule.ecspect.analytic.context",type="keyword",allowed_values=["generating_rule","generating_policy"]}]}"#,
        )?;
        let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let reference = ecspect_core::evaluate(&repository.join("reference/ocsf/1.9.0.ncl"), None)?;
        let records = json!({"source_path":["firewall_rule"],"source_object":"firewall_rule","target_collection":"rule",
        "scope":["ecspect.analytic.context","generating_rule"],"fields":[{"source":"name","target":"name"},{"source":"uid","target":"id"}],"linked_records":[],
        "integers":[{"source":"rate_limit","target":"ecspect.firewall.rate_limit","decimal":{"target":"ecspect.firewall.rate_limit_decimal","max_bytes":32766}}]});
        for (name, refinement, expected) in [
            ("unbounded", json!({"lexical":"integer_decimal"}), true),
            ("plain_text", json!({}), true),
            ("number_text", json!({"lexical":"json_number"}), true),
            ("long_only", json!({"lexical":"long_decimal"}), false),
            (
                "nonnegative_only",
                json!({"lexical":"nonnegative_integer_decimal"}),
                false,
            ),
            (
                "finite_values",
                json!({"lexical":"integer_decimal","allowed_values":["9223372036854775808"]}),
                false,
            ),
            (
                "short_text",
                json!({"lexical":"integer_decimal","max_length":20}),
                false,
            ),
            (
                "long_minimum",
                json!({"lexical":"integer_decimal","min_length":20}),
                false,
            ),
            (
                "exact_bound",
                json!({"lexical":"integer_decimal","max_length":32766,"min_length":19}),
                true,
            ),
        ] {
            let mut field = json!({"cardinality":"scalar"});
            field
                .as_object_mut()
                .ok_or("field")?
                .extend(refinement.as_object().ok_or("refinement")?.clone());
            // The foreign branch is intentionally incompatible; only generating_rule
            // is selected by the constructor's scope.
            let schema = json!({"record":"decimal","schema":{"format_version":1,"fields":{"rule":{"cardinality":"array",
                "fields":{"id":{"cardinality":"scalar"},"name":{"cardinality":"scalar"},"ecspect.analytic.context":{"cardinality":"scalar"},"ecspect.firewall.rate_limit":{"cardinality":"scalar"}},
                "variant":{"field":"ecspect.analytic.context","required":true,"cases":{
                    "generating_rule":{"fields":{"ecspect.firewall.rate_limit_decimal":field}},
                    "generating_policy":{"fields":{"ecspect.firewall.rate_limit_decimal":{"cardinality":"scalar","lexical":"long_decimal"}}}
                }}
            }}}});
            fs::write(fixture.0.join("catalogue/record.ncl"), nickel(&schema)?)?;
            let native = ValidationPlan::compile(
                &Catalogue::load(&fixture.0)?,
                &Selection::Record {
                    definition: "records/decimal".into(),
                },
            )?;
            let prepared =
                FreshLinkedRecordPlan::compile(&records, &reference, "user_access", &native);
            assert_eq!(
                prepared.is_ok(),
                expected,
                "{name}: preparation must cover the selected decimal domain: {:?}",
                prepared.as_ref().err()
            );
            if name == "long_only" {
                let checked=native.validate_raw(br#"{"rule":[{"name":"n","ecspect":{"analytic":{"context":"generating_rule"},"firewall":{"rate_limit_decimal":"9223372036854775808"}}}]}"#)?;
                assert!(!checked.structure_valid());
            }
        }
        Ok(())
    }
}
