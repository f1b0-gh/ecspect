//! Refusal of malformed or unjustified executable correspondence declarations.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{env, path::PathBuf};

#[test]
fn guarded_integer_declarations_require_real_types_bounded_routes_and_independence()
-> Result<(), Error> {
    let root = env::var_os("ECSPECT_PROCESS_EXIT_ROOT")
        .map(PathBuf::from)
        .or_else(|| option_env!("CARGO_MANIFEST_DIR").map(|p| PathBuf::from(p).join("../..")))
        .ok_or_else(|| Error::Invalid("explicit catalogue root required".into()))?;
    let catalogue = Catalogue::load(&root)?;
    let original = ecspect_core::evaluate(
        &root.join("correspondences/native/process_activity_exit_code.ncl"),
        None,
    )?;
    let encode = |value: &Value| -> Result<Vec<u8>, Error> {
        Ok(format!(
            "std.deserialize 'Json {}",
            serde_json::to_string(&serde_json::to_string(value)?)?
        )
        .into_bytes())
    };
    // Positive preparation is essential: a broken catalogue must not make every
    // negative mutation appear to be correctly rejected.
    ConversionPlan::compile(&catalogue, &encode(&original)?)?;
    for (field, value) in [
        ("source_activities", json!([])),
        ("source_activities", json!([2, 2])),
        ("source_activities", json!([999])),
        ("source_owner", json!([])),
        ("source_owner", json!(["actor"])),
        ("source_object", json!("user")),
        ("source_identity", json!("pid")),
        ("source_field", json!("not_an_ocsf_field")),
        ("target_identity", json!("process.pid")),
        ("target_identity", json!("process.exit_code")),
        ("target_identity", json!("process.parent.entity_id")),
        ("target_object", json!("objects/native/user")),
    ] {
        let mut declaration = original.clone();
        declaration["rules"][0][field] = value;
        assert!(
            ConversionPlan::compile(&catalogue, &encode(&declaration)?).is_err(),
            "unexpectedly admitted {field}"
        );
    }
    let mut mixed = original.clone();
    mixed["routes"][0]["source_activities"] = json!([1, 2]);
    mixed["routes"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture routes".into()))?
        .remove(1);
    let err = ConversionPlan::compile(&catalogue, &encode(&mixed)?)
        .err()
        .ok_or_else(|| Error::Invalid("mixed activity route admitted".into()))?;
    assert!(
        err.to_string().contains("mixes permitted and forbidden"),
        "{err}"
    );
    let mut dependent = original;
    dependent["rules"].as_array_mut().ok_or_else(|| Error::Invalid("fixture rules".into()))?.push(json!({
        "operation":"identity_string", "source_field":"message", "target_path":"process.entity_id",
        "meaning":"Invalid test: the projected identity cannot also be an independent witness."
    }));
    let err = ConversionPlan::compile(&catalogue, &encode(&dependent)?)
        .err()
        .ok_or_else(|| Error::Invalid("self-created identity admitted".into()))?;
    assert!(err.to_string().contains("independent context"), "{err}");
    println!("one valid declaration and fourteen invalid mutations checked");
    Ok(())
}
