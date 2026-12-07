use ecspect_core::{
    Error,
    model::observables::ObservableCatalogue,
    observables::{
        Compiler,
        extract::{ExtractionError, ExtractionLimits},
    },
    raw_document::{Limits, RawDocument},
    validation::SchemaCompiler,
};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn extraction_rechecks_fixed_input_limits_even_after_a_more_permissive_parse()
-> Result<(), Box<dyn std::error::Error>> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let definitions: ObservableCatalogue = serde_json::from_value(
        json!({"format_version":1,"observables":{"ip":{"value_type":"ip","fields":[{"path":"source.ip","owner":"source"}]}}}),
    )?;
    let plan = Compiler::new(&native)
        .compile(&definitions)
        .map_err(|f| Error::Invalid(format!("{f:?}")))?;
    let byte_heavy = serde_json::to_vec(&json!({"opaque":"x".repeat(1024*1024)}))?;
    let node_heavy = serde_json::to_vec(&json!({"opaque":vec![0;65_536]}))?;
    let mut deep = "0".to_owned();
    for _ in 0..66 {
        deep = format!("{{\"x\":{deep}}}");
    }
    let repeated_paths = serde_json::to_vec(&json!({"a".repeat(4096):vec![0;4096]}))?;
    for (name, bytes) in [
        ("bytes", byte_heavy),
        ("nodes", node_heavy),
        ("depth", deep.into_bytes()),
        ("expanded_paths", repeated_paths),
    ] {
        let document = RawDocument::parse_with_limits(
            &bytes,
            Limits {
                max_bytes: 2 * 1024 * 1024,
                max_depth: 100,
                max_nodes: 100_000,
            },
        )?;
        assert!(
            matches!(
                plan.extract(&document, &[], ExtractionLimits::default()),
                Err(ExtractionError::Limit(_))
            ),
            "{name}"
        );
    }
    Ok(())
}
