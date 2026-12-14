//! The authored conversion cannot widen bounds or write its independent controls.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use std::{fs, path::PathBuf, sync::OnceLock};
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn declaration() -> Result<String, Error> {
    Ok(fs::read_to_string(root().join(
        "correspondences/native/cloud_resources_inventory_identity_integers.ncl",
    ))?)
}
fn positive() -> Result<(), Error> {
    static CHECK: OnceLock<Result<(), Error>> = OnceLock::new();
    CHECK
        .get_or_init(|| {
            ConversionPlan::compile(&Catalogue::load(&root())?, declaration()?.as_bytes())
                .map(|_| ())
        })
        .as_ref()
        .map(|_| ())
        .map_err(|error| Error::Invalid(error.to_string()))
}
fn changed(original: &str, before: &str, after: &str, refusal: &str) -> Result<(), Error> {
    assert_eq!(
        original.matches(before).count(),
        1,
        "mutation must affect one authored expression"
    );
    let candidate = original.replace(before, after);
    let result = ConversionPlan::compile(&Catalogue::load(&root())?, candidate.as_bytes());
    assert!(
        matches!(result, Err(Error::Invalid(reason)) if reason == refusal),
        "declaration mutation failed at another boundary"
    );
    Ok(())
}
#[test]
fn decimal_encoding_bound_is_required_and_cannot_exceed_keyword_limit() -> Result<(), Error> {
    positive()?;
    for bound in [0, 32767] {
        changed(
            &declaration()?,
            "max_decimal_bytes = 32766,",
            &format!("max_decimal_bytes = {bound},"),
            "invalid referenced object integer fallback declaration",
        )?;
    }
    Ok(())
}
#[test]
fn alternate_destinations_cannot_alias_numeric_or_other_rules() -> Result<(), Error> {
    positive()?;
    let original = declaration()?;
    changed(
        &original,
        "target_decimal_path = \"event.ecspect.identity_configuration.%{target}_decimal\",",
        "target_decimal_path = \"event.ecspect.identity_configuration.%{target}\",",
        "invalid, duplicate or overlapping conversion target",
    )?;
    changed(
        &original,
        "target_decimal_path = \"event.ecspect.identity_configuration.%{target}_decimal\",",
        "target_decimal_path = if target == \"idle_timeout_minutes\" then \"event.ecspect.identity_configuration.duration_minutes_decimal\" else \"event.ecspect.identity_configuration.%{target}_decimal\",",
        "invalid, duplicate or overlapping conversion target",
    )?;
    Ok(())
}
#[test]
fn decimal_destination_cannot_write_the_role_used_to_authorize_its_owner() -> Result<(), Error> {
    positive()?;
    changed(
        &declaration()?,
        "target_decimal_path = \"event.ecspect.identity_configuration.%{target}_decimal\",",
        "target_decimal_path = if target == \"duration_minutes\" then \"event.ecspect.identity_configuration.context\" else \"event.ecspect.identity_configuration.%{target}_decimal\",",
        "object witnesses and alternative fields require independent context",
    )
}
