use ecspect_core::{
    analytics::observations::{
        PreparationError,
        values::{ValueError, ValuePlan},
    },
    observables::extract::ExtractedAtom,
    raw_document::RawDocument,
};
type Result = std::result::Result<(), Box<dyn std::error::Error>>;

#[test]
fn numeric_token_budget_accepts_32000_bytes_and_refuses_32001_before_key_encoding() -> Result {
    let exact = format!("1.{}", "0".repeat(31_998));
    let too_large = format!("{exact}0");
    let a = RawDocument::parse(exact.as_bytes())?;
    let b = RawDocument::parse(too_large.as_bytes())?;
    for kind in ["long", "double"] {
        let plan = ValuePlan::new(kind)?;
        let atom = ExtractedAtom::Original(a.root());
        let checked = plan.check(&atom)?;
        assert!(checked.comparison_key()?.len() < 128);
        assert_eq!(serde_json::to_string(checked.original())?, exact);
        assert!(matches!(
            plan.check(&ExtractedAtom::Original(b.root())),
            Err(ValueError::Limit(_))
        ));
    }
    Ok(())
}

#[test]
fn geo_budget_is_encoded_bytes_including_the_json_string_quotes() -> Result {
    let plan = ValuePlan::new("geo_point")?;
    let exact = serde_json::to_vec(&"u".repeat(31_998))?;
    let too_large = serde_json::to_vec(&"u".repeat(31_999))?;
    assert_eq!(exact.len(), 32_000);
    let a = RawDocument::parse(&exact)?;
    let b = RawDocument::parse(&too_large)?;
    plan.check(&ExtractedAtom::Original(a.root()))?;
    assert!(matches!(
        plan.check(&ExtractedAtom::Original(b.root())),
        Err(ValueError::Encoding(PreparationError::Limit(
            "geo comparison bytes"
        )))
    ));
    Ok(())
}
