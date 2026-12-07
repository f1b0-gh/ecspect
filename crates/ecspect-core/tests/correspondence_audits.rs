use ecspect_core::{Error, evaluate};
use serde_json::json;
use std::path::Path;

#[test]
fn numeric_audit_witnesses_preserve_exact_json_tokens() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let audits = evaluate(&root.join("correspondences/audits.ncl"), None)?;
    let numeric = &audits["reference/ecs/native-user-risk-scores.yml"]["numeric_controls"];
    assert_eq!(numeric["encoding"], "json_number_tokens");
    assert_eq!(numeric["predicate"], "exact_float32_integer");
    assert_eq!(
        numeric["accepted"],
        json!([
            "0",
            "-1",
            "16777216",
            "16777218",
            "1208925819614629174706176",
            "-1208925819614629174706176"
        ])
    );
    assert_eq!(numeric["normalized_range"], json!(["0", "100"]));
    assert_eq!(numeric["rejected_source_type"], json!(["0.5"]));
    assert_eq!(
        numeric["rejected_source_valid_native_inexact"],
        json!(["16777217", "340282366920938463463374607431768211456"])
    );
    Ok(())
}
