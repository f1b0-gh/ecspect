use super::*;

#[test]
fn imports_keep_local_helpers_and_literal_import_text() -> Result<(), Error> {
    let f = Fixture::new()?;
    f.package("demo", "", "")?;
    f.source("demo", "base.ncl", b"true")?;
    f.source("demo", "fragments/helper.ncl", br#"import "../base.ncl""#)?;
    let package = f.source(
        "demo",
        "object.ncl",
        br#"
        # import "../../external.ncl" is just a comment
        let helper = import "./fragments/helper.ncl" in
        { message = "import external", enabled = helper }
    "#,
    )?;
    let set = PackageSet::capture(&Catalogue::load(&f.base())?, &f.plan(&[package])?)?;
    assert_eq!(set.packages()[0].files().count(), 4);
    Ok(())
}

#[test]
fn imports_refuse_uncaptured_paths_including_unused_and_annotated_terms() -> Result<(), Error> {
    let f = Fixture::new()?;
    f.package("demo", "", "")?;
    let base = Catalogue::load(&f.base())?;
    for source in [
        r#"import "missing.ncl""#,
        r#"import "../external.ncl""#,
        r#"import "/tmp/ecspect-external.ncl""#,
        r#"let unused = import "../external.ncl" in {}"#,
        r#"{x | (import "../external.ncl") = true}"#,
        r#"let unused = "%{import "../external.ncl"}" in {}"#,
        r#"import unknown_package"#,
        r#"import "sample.log""#,
    ] {
        let package = f.source("demo", "object.ncl", source.as_bytes())?;
        let error = PackageSet::capture(&base, &f.plan(&[package])?)
            .err()
            .ok_or_else(|| Error::Invalid(format!("uncaptured import accepted: {source}")))?;
        assert!(error.to_string().contains("import"), "{error}");
        assert!(error.to_string().contains("object.ncl"), "{error}");
    }
    Ok(())
}

#[test]
fn imports_refuse_cycles_and_invalid_nickel_before_evaluation() -> Result<(), Error> {
    let f = Fixture::new()?;
    f.package("demo", "", "")?;
    f.source("demo", "helper.ncl", br#"import "object.ncl""#)?;
    let package = f.source("demo", "object.ncl", br#"import "helper.ncl""#)?;
    let base = Catalogue::load(&f.base())?;
    let error = PackageSet::capture(&base, &f.plan(&[package])?)
        .err()
        .ok_or_else(|| Error::Invalid("cyclic imports accepted".into()))?;
    assert!(error.to_string().contains("cycle"), "{error}");
    let package = f.source("demo", "object.ncl", b"{")?;
    assert!(PackageSet::capture(&base, &f.plan(&[package])?).is_err());
    Ok(())
}
