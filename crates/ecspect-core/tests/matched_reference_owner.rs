//! Explicit native reuse permission; this does not redefine the ECS field.
use ecspect_core::{Error, catalogue::Kind, compatibility::Compatibility, model};
use serde_json::json;

#[test]
fn matched_reference_reuse_is_exact_and_role_scoped() -> Result<(), Error> {
    let checker = Compatibility::load()?;
    let owner = "objects/native/matched_indicator";
    let object = json!({"name":"ecs_matched_indicator","instantiated_as":"matched_indicator",
        "roles":["target"],"fields":[],"ecs_fields":{"target":[
            "threat.enrichments.indicator.name","threat.enrichments.indicator.type",
            "threat.enrichments.indicator.confidence","threat.enrichments.indicator.reference"]}});
    let findings =
        checker.check_definition(owner, &model::decode(Kind::NativeObject, object.clone())?)?;
    assert!(
        findings.is_empty(),
        "reference ownership refused: {findings:?}"
    );
    for target in [
        "threat.indicator.reference",
        "source.ip",
        "threat.enrichments.indicator.url.full",
        "threat.enrichments.indicator.reference.child",
    ] {
        let mut changed = object.clone();
        changed["ecs_fields"]["target"] = json!([target]);
        let findings =
            checker.check_definition(owner, &model::decode(Kind::NativeObject, changed)?)?;
        assert!(
            findings
                .iter()
                .any(|finding| finding.code == "I2" && finding.subject == target),
            "unapproved target {target}: {findings:?}"
        );
    }
    let mut changed = object;
    changed["roles"] = json!(["actor"]);
    changed["ecs_fields"] = json!({"actor":["threat.enrichments.indicator.reference"]});
    let findings = checker.check_definition(owner, &model::decode(Kind::NativeObject, changed)?)?;
    assert!(findings.iter().any(|finding| finding.code == "I2"));
    Ok(())
}
