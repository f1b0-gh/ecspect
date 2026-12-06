//! Exercise pending scalar ownership before publication.
use super::*;

#[test]
fn scalar_file_inline_attachment_uses_its_exact_pointer() -> Result<(), Error> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = crate::catalogue::Catalogue::load(&root)?;
    let native = ValidationPlan::compile(
        &catalogue,
        &crate::validation::Selection::Record {
            definition: "records/unclassified".into(),
        },
    )?;
    let original = RawDocument::parse(br#"{"kept":{"id":"original"}}"#)?;
    let staged = RawDocument::parse(br#"{"kept":{"id":"original"},"taken":{"id":"staged"}}"#)?;
    let failure = |e: Refusal| invalid(format!("Unexpected scalar construction refusal: {e:?}"));
    let mut construction =
        Construction::new_fresh(Vec::new(), &native, &original, &staged).map_err(failure)?;
    assert!(matches!(
        construction.construct_scalar("kept", "{}".into()),
        Err(Refusal::TargetConflict)
    ));
    assert!(matches!(
        construction.construct_scalar("taken", "{}".into()),
        Err(Refusal::TargetConflict)
    ));
    construction
        .construct_scalar(
            "file",
            r#"{"name":"source", "size":9007199254740993}"#.into(),
        )
        .map_err(failure)?;
    let mut budget = 4096;
    assert!(matches!(
        construction.insert_inline("/file/0", "ecspect.owner_ref", &"/related/0", &mut budget),
        Err(Refusal::Association)
    ));
    construction
        .insert_inline("/file", "ecspect.owner_ref", &"/related/0", &mut budget)
        .map_err(failure)?;
    assert!(matches!(
        construction.insert_inline("/file", "ecspect.owner_ref", &"/related/1", &mut budget),
        Err(Refusal::TargetConflict)
    ));
    construction
        .append("related", r#"{"name":"independent"}"#.into())
        .map_err(failure)?;
    let output = construction
        .render(r#"{"kept":{"id":"original"},"taken":{"id":"staged"}}"#)
        .map_err(failure)?;
    let value: serde_json::Value = serde_json::from_str(&output)?;
    assert_eq!(value["file"]["ecspect"]["owner_ref"], "/related/0");
    assert_eq!(value["file"]["size"], 9_007_199_254_740_993_i64);
    assert_eq!(value["related"][0]["name"], "independent");
    assert_eq!(value["kept"]["id"], "original");
    assert_eq!(value["taken"]["id"], "staged");
    Ok(())
}
