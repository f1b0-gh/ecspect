use ecspect_core::{Error, catalogue::Catalogue, packages::PackageSet};
use std::fs;
#[path = "packages/support.rs"]
mod support;
use support::{Fixture, hash};
#[path = "packages/cleanup.rs"]
mod cleanup;
#[path = "packages/composition.rs"]
mod composition;
#[path = "packages/datasets.rs"]
mod datasets;
#[path = "packages/full_catalogue.rs"]
mod full_catalogue;
#[path = "packages/imports.rs"]
mod imports;
#[path = "packages/replay.rs"]
mod replay;
#[path = "packages/retirement.rs"]
mod retirement;
#[path = "packages/transition.rs"]
mod transition;

#[test]
fn capture_is_pinned_owned_and_independent_of_acquisition_paths() -> Result<(), Error> {
    let f = Fixture::new()?;
    let package = f.package("acme.demo", "", "")?;
    let plan = f.plan(std::slice::from_ref(&package))?;
    let base = Catalogue::load(&f.base())?;
    let captured = PackageSet::capture(&base, &plan)?;
    assert_eq!(captured.candidate_version(), "V20261120.1");
    assert_eq!(captured.packages().len(), 1);
    let first = &captured.packages()[0];
    assert_eq!(first.identity().id, "acme.demo");
    assert_eq!(first.identity().manifest_sha256, package.1);
    assert_eq!(hash(first.manifest_source()), package.1);
    assert_eq!(first.source("sample.log"), Some([0xff, 0, 42].as_slice()));
    assert!(first.source("../sample.log").is_none());
    assert_eq!(first.files().count(), 2);
    assert!(captured.allows_dependency("acme.demo", "acme.demo"));
    assert!(!captured.allows_dependency("missing", "missing"));
    fs::rename(
        f.0.join("acquisition/acme.demo/manifest.ncl"),
        f.0.join("acquisition/acme.demo/renamed.ncl"),
    )?;
    f.plan(&[("acme.demo/renamed.ncl".into(), package.1.clone())])?;
    fs::rename(f.0.join("acquisition"), f.0.join("moved"))?;
    let moved = PackageSet::capture(&base, &f.0.join("moved/plan.ncl"))?;
    assert_eq!(captured.base_fingerprint(), moved.base_fingerprint());
    assert_eq!(first.identity(), moved.packages()[0].identity());
    fs::remove_dir_all(f.0.join("moved"))?;
    assert_eq!(first.source("sample.log"), Some([0xff, 0, 42].as_slice()));
    Ok(())
}

#[test]
fn capture_refuses_payload_drift_and_unlisted_files() -> Result<(), Error> {
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let plan = f.plan(&[package])?;
    let base = Catalogue::load(&f.base())?;
    let path = f.0.join("acquisition/demo/sample.log");
    fs::write(&path, b"changed")?;
    assert!(PackageSet::capture(&base, &plan).is_err());
    fs::write(&path, [0xff, 0, 42])?;
    fs::write(f.0.join("acquisition/demo/unlisted.txt"), b"extra")?;
    assert!(PackageSet::capture(&base, &plan).is_err());
    fs::remove_file(f.0.join("acquisition/demo/unlisted.txt"))?;
    fs::remove_file(path)?;
    assert!(PackageSet::capture(&base, &plan).is_err());
    Ok(())
}

#[test]
fn capture_requires_exact_base_versions_and_manifest_digest() -> Result<(), Error> {
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let plan = f.plan(&[package])?;
    let base = Catalogue::load(&f.base())?;
    let original = fs::read_to_string(&plan)?;
    for text in [
        original.replace("V20261111", "V20261110"),
        original.replace("V20261120.1", "V20261111"),
        original.replace("V20261120.1", "V20260230"),
        original.replace("demo/manifest.ncl", "../demo/manifest.ncl"),
        original.replace("format_version=1", "format_version=2"),
    ] {
        fs::write(&plan, text)?;
        assert!(PackageSet::capture(&base, &plan).is_err());
    }
    fs::write(&plan, original)?;
    fs::write(f.0.join("acquisition/demo/manifest.ncl"), b"# changed")?;
    assert!(PackageSet::capture(&base, &plan).is_err());
    Ok(())
}

#[test]
fn capture_metadata_is_standalone_but_import_text_is_literal() -> Result<(), Error> {
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let plan = f.plan(&[package])?;
    let base = Catalogue::load(&f.base())?;
    let original = fs::read_to_string(&plan)?;
    fs::write(
        &plan,
        format!("# import is a comment\nlet note = \"import foo\" in {original}"),
    )?;
    PackageSet::capture(&base, &plan)?;
    fs::write(f.0.join("acquisition/foreign.ncl"), "true")?;
    for prefix in [
        "let unused = import \"foreign.ncl\" in ",
        "let unused = \"%{import \"foreign.ncl\"}\" in ",
    ] {
        fs::write(&plan, format!("{prefix}{original}"))?;
        let error = PackageSet::capture(&base, &plan)
            .err()
            .ok_or_else(|| Error::Invalid("metadata import accepted".into()))?;
        assert!(error.to_string().contains("import"), "{error}");
    }
    Ok(())
}

#[test]
fn capture_dependencies_are_exact_explicit_and_transitive() -> Result<(), Error> {
    let f = Fixture::new()?;
    let a = f.package("a", "", "")?;
    let dep_a = format!(r#"{{id="a",version="1.0.0",manifest_sha256="{}"}}"#, a.1);
    let b = f.package("b", &dep_a, "")?;
    let dep_b = format!(r#"{{id="b",version="1.0.0",manifest_sha256="{}"}}"#, b.1);
    let c = f.package("c", &dep_b, "")?;
    let base = Catalogue::load(&f.base())?;
    let plan = f.plan(&[c.clone(), a.clone(), b.clone()])?;
    let captured = PackageSet::capture(&base, &plan)?;
    let ids: Vec<_> = captured
        .packages()
        .iter()
        .map(|p| p.identity().id.as_str())
        .collect();
    assert_eq!(ids, ["a", "b", "c"]);
    assert!(captured.allows_dependency("c", "a"));
    assert!(!captured.allows_dependency("a", "c"));
    assert!(PackageSet::capture(&base, &f.plan(&[c, b.clone()])?).is_err());
    assert!(PackageSet::capture(&base, &f.plan(&[a.clone(), a, b])?).is_err());
    Ok(())
}

#[test]
fn capture_preserves_typed_custom_to_native_deprecation() -> Result<(), Error> {
    let f = Fixture::new()?;
    let deprecation = r#"{field="dns.ecspect.demo.flag",replacement="dns.ecspect.native.flag",since="V20261120.1",reason="native model now available",migration={kind="manual",detail="qualify meaning before conversion"}}"#;
    let package = f.package("demo", "", deprecation)?;
    let captured = PackageSet::capture(&Catalogue::load(&f.base())?, &f.plan(&[package])?)?;
    let item = &captured.packages()[0].deprecations()[0];
    assert_eq!(item.field, "dns.ecspect.demo.flag");
    assert_eq!(item.replacement, "dns.ecspect.native.flag");
    assert_eq!(item.since, "V20261120.1");
    assert!(captured.packages()[0].source("object.ncl").is_some());
    // This stage captures declarations; the composition must still resolve the target.
    Ok(())
}

#[test]
fn capture_refuses_ambiguous_or_unowned_deprecation_metadata() -> Result<(), Error> {
    let f = Fixture::new()?;
    let declaration = r#"{field="dns.ecspect.demo.flag",replacement="dns.ecspect.native.flag",since="V20261120.1",reason="native model now available",migration={kind="identity",detail="candidate mapping"}}"#;
    let base = Catalogue::load(&f.base())?;
    for (n, text) in [
        declaration.replace("dns.ecspect.native.flag", "dns.ecspect.demo.flag"),
        declaration.replace("field=\"dns.ecspect.demo.flag\"", "field=\"unowned.field\""),
        declaration.replace("V20261120.1", "invalid"),
        declaration.replace("native model now available", " "),
        declaration.replace("kind=\"identity\"", "kind=\"guess\""),
        format!("{declaration},{declaration}"),
    ]
    .iter()
    .enumerate()
    {
        let package = f.package(&format!("test{n}"), "", text)?;
        assert!(PackageSet::capture(&base, &f.plan(&[package])?).is_err());
    }
    Ok(())
}

#[test]
fn capture_refuses_symlinks_and_oversized_metadata() -> Result<(), Error> {
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let plan = f.plan(&[package])?;
    let base = Catalogue::load(&f.base())?;
    #[cfg(unix)]
    {
        let path = f.0.join("acquisition/demo/sample.log");
        fs::rename(&path, f.0.join("outside.log"))?;
        std::os::unix::fs::symlink(f.0.join("outside.log"), &path)?;
        assert!(PackageSet::capture(&base, &plan).is_err());
        fs::remove_file(&path)?;
        fs::rename(f.0.join("outside.log"), &path)?;
    }
    fs::write(&plan, vec![b' '; 512 * 1024 + 1])?;
    assert!(PackageSet::capture(&base, &plan).is_err());
    Ok(())
}

#[test]
fn capture_validates_manifest_contents_after_the_raw_hash_matches() -> Result<(), Error> {
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let path = f.0.join("acquisition").join(&package.0);
    let original = fs::read_to_string(&path)?;
    let base = Catalogue::load(&f.base())?;
    for changed in [
        original.replace("ecs_version=\"9.5.0\"", "ecs_version=\"9.4.0\""),
        original.replace("ocsf_version=\"1.9.0\"", "ocsf_version=\"1.8.0\""),
        original.replace("version=\"1.0.0\"", "version=\"01.0.0\""),
        original.replace("maintainer=\"fixture\"", "maintainer=\" \""),
        original.replace("kind=\"extension_object\"", "kind=\"native_object\""),
        original.replace("id=\"demo\"", "id=\"demo..invalid\""),
        original.replacen('{', "{unknown_field=true,", 1),
        original.replace(
            "entry={id=\"objects/extensions/demo\",kind=\"extension_object\"}",
            "entry=null",
        ),
        format!("let unused = import \"object.ncl\" in {original}"),
    ] {
        fs::write(&path, &changed)?;
        let plan = f.plan(&[(package.0.clone(), hash(changed.as_bytes()))])?;
        let error = PackageSet::capture(&base, &plan)
            .err()
            .ok_or_else(|| Error::Invalid("invalid pinned manifest accepted".into()))?;
        assert!(
            error.to_string().contains("package demo/manifest.ncl"),
            "{error}"
        );
    }
    Ok(())
}

#[test]
fn capture_refuses_dependency_version_or_digest_substitution() -> Result<(), Error> {
    let f = Fixture::new()?;
    let a = f.package("a", "", "")?;
    let dep = format!(r#"{{id="a",version="1.0.0",manifest_sha256="{}"}}"#, a.1);
    let b = f.package("b", &dep, "")?;
    let path = f.0.join("acquisition").join(&b.0);
    let original = fs::read_to_string(&path)?;
    let base = Catalogue::load(&f.base())?;
    for changed in [
        original.replace(&dep, &dep.replace("1.0.0", "2.0.0")),
        original.replace(&dep, &dep.replace(&a.1, &"0".repeat(64))),
        original.replace(
            &format!("dependencies=[{dep}]"),
            &format!("dependencies=[{dep},{dep}]"),
        ),
    ] {
        fs::write(&path, &changed)?;
        let plan = f.plan(&[a.clone(), (b.0.clone(), hash(changed.as_bytes()))])?;
        assert!(PackageSet::capture(&base, &plan).is_err());
    }
    Ok(())
}

#[test]
fn capture_rejects_empty_or_oversized_selection_before_opening_manifests() -> Result<(), Error> {
    let f = Fixture::new()?;
    let base = Catalogue::load(&f.base())?;
    for packages in [
        vec![],
        (0..65)
            .map(|n| (format!("p{n}/manifest.ncl"), "a".repeat(64)))
            .collect(),
    ] {
        let error = PackageSet::capture(&base, &f.plan(&packages)?)
            .err()
            .ok_or_else(|| Error::Invalid("invalid package count accepted".into()))?;
        assert!(error.to_string().contains("package plan"), "{error}");
    }
    Ok(())
}

#[test]
fn capture_refuses_root_reference_drift_even_when_snapshot_is_repinned() -> Result<(), Error> {
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    fs::write(f.base().join("reference/ecs/9.5.0.ncl"), "{}")?;
    let plan = f.plan(&[package])?;
    let error = PackageSet::capture(&Catalogue::load(&f.base())?, &plan)
        .err()
        .ok_or_else(|| Error::Invalid("repinned modified ECS reference accepted".into()))?;
    assert!(error.to_string().contains("reference"), "{error}");
    Ok(())
}

#[path = "packages/site.rs"]
mod site;
