use ecspect_core::{Error, catalogue::Catalogue, consultation, documentation::NativeDocumentation};
use serde_json::json;
use std::{env, fs, path::PathBuf};
const TARGET: &str = "entity.target.ecspect.whois.as.number";
const OWNER: &str = r#"{name="whois_metadata",instantiated_as="whois",roles=["target"],fields=[{path="entity.target.ecspect.whois.as.number",type="long",ecs_reuse="threat.indicator.as.number"}]}"#;
struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn consultation_shows_ecs_source_meaning_without_claiming_native_placement() -> Result<(), Error> {
    let run = env::var_os("ECSPECT_TEST_RUN")
        .ok_or_else(|| Error::Invalid("test run required".into()))?;
    let fixture =
        Fixture(PathBuf::from(run).join(format!("ecs-reuse-consultation-{}", std::process::id())));
    fs::create_dir(&fixture.0)?;
    fs::create_dir(fixture.0.join("catalogue"))?;
    fs::write(
        fixture.0.join("catalogue/manifest.ncl"),
        r#"{format_version=1,ecs_version="9.5.0",entries=[{id="objects/whois",kind="extension_object",module="owner.ncl"}]}"#,
    )?;
    fs::write(fixture.0.join("catalogue/owner.ncl"), OWNER)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let docs = NativeDocumentation::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let answer = consultation::field(&catalogue, &docs, "objects/whois", TARGET)?;
    assert!(answer["native"].is_null());
    assert_eq!(answer["additive"]["origin"], "ecspect");
    assert_eq!(
        answer["additive"]["field"]["ecs_reuse"],
        "threat.indicator.as.number"
    );
    assert_eq!(answer["ecs_reuse"]["placement"], "ecspect_extension");
    assert_eq!(answer["ecs_reuse"]["target"], TARGET);
    let source = docs
        .get("threat.indicator.as.number")
        .ok_or_else(|| Error::Invalid("native source documentation".into()))?;
    assert_eq!(answer["ecs_reuse"]["source"], serde_json::to_value(source)?);
    assert_eq!(
        answer["documentation_status"],
        json!("ecs_derived_definition_available")
    );
    assert_eq!(answer["qualification"]["semantic_mapping"], "not_evaluated");
    fs::write(
        fixture.0.join("catalogue/owner.ncl"),
        OWNER.replace("threat.indicator.as.number", "source.as.number"),
    )?;
    assert!(consultation::field(&catalogue, &docs, "objects/whois", TARGET).is_err());
    Ok(())
}
