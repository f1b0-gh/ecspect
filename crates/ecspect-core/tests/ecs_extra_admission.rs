//! Full native admission must include the SDK's embedded ECS field authority.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    ecs::EcsReference,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::OnceLock};

fn plans() -> Result<&'static Vec<ValidationPlan>, Error> {
    static PLANS: OnceLock<Result<Vec<ValidationPlan>, Error>> = OnceLock::new();
    PLANS
        .get_or_init(|| {
            let root =
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/ecs_extra_fixtures/minimal");
            assert!(!root.join("reference").exists());
            let selections = [
                Selection::Event {
                    definition: "events/process".into(),
                    activity: "terminate".into(),
                    profiles: vec![],
                },
                Selection::Record {
                    definition: "records/action".into(),
                },
                Selection::State {
                    definition: "states/inventory".into(),
                },
            ];
            let plans = ValidationPlan::compile_many(&Catalogue::load(&root)?, &selections)?;
            assert!(!root.join("reference").exists());
            Ok(plans)
        })
        .as_ref()
        .map_err(|e| Error::Invalid(e.to_string()))
}

fn base(index: usize) -> Value {
    match index {
        0 => {
            json!({"ecspect":{"class":"process","activity":"terminate"},"event":{"action":"producer.explicit_action"}})
        }
        1 => json!({"event":{"action":"producer.explicit_action"}}),
        _ => {
            json!({"event":{"kind":"state","action":"producer.explicit_action"},"host":{"name":"host-1"}})
        }
    }
}

#[test]
fn minimal_event_record_and_state_preserve_valid_optional_fields() -> Result<(), Error> {
    for (index, plan) in plans()?.iter().enumerate() {
        assert!(
            plan.validate_raw(&serde_json::to_vec(&base(index))?)?
                .structure_valid()
        );
        let mut value = base(index);
        value["network"] = json!({"bytes":9007199254740993_i64});
        value["labels"] = json!({"network.bytes":"literal", "process.pe.imphash":"literal"});
        value["vendor"] = json!({"network":{"bytes":"opaque-to-ECS"}});
        let raw = serde_json::to_vec(&value)?;
        let report = plan.validate_raw(&raw)?;
        assert!(report.structure_valid(), "{report:?}");
        assert_eq!(serde_json::from_slice::<Value>(&raw)?, value);
    }
    Ok(())
}

#[test]
fn additional_domains_refuse_with_explicit_embedded_authority_for_all_selections()
-> Result<(), Error> {
    let reference = EcsReference::load()?;
    for (index, plan) in plans()?.iter().enumerate() {
        let mut value = base(index);
        value["network"] = json!({"bytes":1.5});
        let report = plan.validate_raw(&serde_json::to_vec(&value)?)?;
        assert!(
            !report.structure_valid(),
            "undeclared ECS value admitted for selection {index}"
        );
        let finding = report
            .diagnostics
            .iter()
            .find(|d| d.diagnostic.path == "/network/bytes")
            .ok_or_else(|| Error::Invalid("missing field diagnostic".into()))?;
        let source = serde_json::to_value(finding.source)?;
        assert_eq!(source["embedded_authority"]["package"], "ecspect-core");
        assert_eq!(source["embedded_authority"]["reference_version"], "9.5.0");
        assert_eq!(
            source["embedded_authority"]["source_sha256"],
            reference.source_sha256()
        );
        assert_eq!(source["module"], "reference/ecs/9.5.0.ncl");
        assert_eq!(source["evaluated_sha256"].as_str().map(str::len), Some(64));
        assert!(plan.sources().any(|s| s.id == finding.source.id));
        assert_eq!(value["event"]["action"], "producer.explicit_action");
    }
    Ok(())
}

#[test]
fn extra_flat_ecs_fields_require_compatibility_and_keep_exact_values() -> Result<(), Error> {
    let plan = &plans()?[1];
    let raw = br#"{"event":{"action":"producer.explicit_action"},"network.bytes":9007199254740993,"labels":{"source.ip":"literal"}}"#;
    assert!(
        !plan.validate_raw(raw)?.structure_valid(),
        "flat ECS fields bypass canonical admission"
    );
    let compatible = plan.with_flat_keys()?;
    let adapted = compatible.prepare(raw)?;
    assert!(adapted.report().structure_valid(), "{:?}", adapted.report());
    assert_eq!(adapted.adapted().original_bytes(), raw);
    assert!(
        adapted
            .document()
            .write_compact()?
            .contains("9007199254740993")
    );
    assert_eq!(
        adapted
            .document()
            .root()
            .get("labels")
            .and_then(|v| v.get("source.ip"))
            .and_then(|v| v.string()),
        Some("literal")
    );
    for raw in [
        r#"{"event":{"action":"producer.explicit_action"},"network.bytes":1.5}"#,
        r#"{"event":{"action":"producer.explicit_action"},"process":{"pe.imphash":42}}"#,
    ] {
        let adapted = compatible.prepare(raw.as_bytes())?;
        assert!(!adapted.report().structure_valid());
    }
    assert!(compatible.prepare(br#"{"event":{"action":"producer.explicit_action"},"network.bytes":1,"network":{"bytes":2}}"#).is_err());
    Ok(())
}

#[test]
fn extra_object_arrays_report_the_invalid_occurrence() -> Result<(), Error> {
    let plan = &plans()?[1];
    let good = br#"{"event":{"action":"producer.explicit_action"},"dns":{"answers":[{"ttl":42},{"ttl":43}]}}"#;
    assert!(plan.validate_raw(good)?.structure_valid());
    let bad = br#"{"event":{"action":"producer.explicit_action"},"dns":{"answers":[{"ttl":42},{"ttl":true}]}}"#;
    let report = plan.validate_raw(bad)?;
    assert!(
        !report.structure_valid(),
        "invalid second DNS response admitted"
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.diagnostic.path == "/dns/answers/1/ttl")
    );
    Ok(())
}
