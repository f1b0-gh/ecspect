use ecspect_core::{Error, catalogue::Catalogue};
use std::{env, error::Error as _, fs, path::PathBuf};
#[test]
fn declared_id_selects_typed_model_and_errors_retain_source() -> Result<(), Error> {
    let parent = PathBuf::from(
        env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("test run required".into()))?,
    );
    let root = parent.join(format!("catalogue-model-{}", std::process::id()));
    fs::create_dir(&root)?;
    fs::create_dir(root.join("catalogue"))?;
    fs::write(
        root.join("catalogue/manifest.ncl"),
        r#"{format_version=1,ecs_version="9.5.0",entries=[{id="events/example",kind="event",module="example.ncl"}]}"#,
    )?;
    fs::write(
        root.join("catalogue/example.ncl"),
        r#"{class="example",domain="identity",schema={format_version=1,fields={"user.name"={required=true}}}}"#,
    )?;
    let catalogue = Catalogue::load(&root)?;
    assert!(
        catalogue
            .typed_definition("events/example")?
            .schema()
            .is_some()
    );
    fs::write(
        root.join("catalogue/example.ncl"),
        r#"{class="example",domain="identity",schema={format_version=1,unknown_constraint=true}}"#,
    )?;
    let error = catalogue
        .typed_definition("events/example")
        .err()
        .ok_or_else(|| Error::Invalid("invalid schema accepted".into()))?;
    assert!(error.to_string().contains("events/example"));
    assert!(error.source().is_some());
    assert!(catalogue.typed_definition("missing").is_err());
    fs::remove_dir_all(root)?;
    Ok(())
}
