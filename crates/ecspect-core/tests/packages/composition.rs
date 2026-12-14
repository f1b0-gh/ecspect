use super::*;
use ecspect_core::packages::prepare;

#[test]
fn composed_profile_validates_events_with_native_rust_plans() -> Result<(), Error> {
    use ecspect_core::validation::{Selection, ValidationPlan};
    let f = Fixture::new()?;
    f.base_source("events/network","event","event.ncl",r#"{class="network_event",domain="network",compatible_event_category=["network"],activities=[{name="observed"}]}"#)?;
    f.package("demo", "", "")?;
    f.source("demo","profile.ncl",br#"{name="demo_profile",classes=["network_event"],requirements={format_version=1,domain="network",fields={"dns.ecspect.demo.flag"={type="boolean"}}}}"#)?;
    let package = f.manifest("demo", |text| {
        text.replace("profiles=[]", "profiles=[\"demo_profile\"]")
            .replace(
                "\"profile.ncl\"={",
                "\"profile.ncl\"={entry={id=\"profiles/demo_profile\",kind=\"profile\"},",
            )
    })?;
    let output = f.0.join("candidate");
    prepare(&f.base(), &f.plan(&[package])?, &output)?;
    let plan = ValidationPlan::compile(
        &Catalogue::load(&output)?,
        &Selection::Event {
            definition: "events/network".into(),
            activity: "observed".into(),
            profiles: vec!["profiles/demo_profile".into()],
        },
    )?;
    let good=br#"{"ecspect":{"class":"network_event","activity":"observed"},"event":{"category":["network"]},"dns":{"ecspect":{"demo":{"flag":true}}}}"#;
    let bad=br#"{"ecspect":{"class":"network_event","activity":"observed"},"event":{"category":["network"]},"dns":{"ecspect":{"demo":{"flag":"yes"}}}}"#;
    assert!(plan.validate_raw(good)?.structure_valid());
    let exported = plan.export_json_schema()?;
    let document: serde_json::Value = serde_json::from_str(&exported)?;
    let composition = plan
        .composition()
        .ok_or_else(|| Error::Invalid("composition missing".into()))?;
    assert_eq!(
        document["x-ecspect-composition"]["receipt_sha256"],
        composition.source_receipt_fingerprint()
    );
    assert_eq!(
        document["x-ecspect-composition"]["base_fingerprint"],
        composition.base_fingerprint()
    );
    assert_eq!(
        document["x-ecspect-composition"]["packages"],
        serde_json::to_value(composition.packages())?
    );
    assert_eq!(document["x-ecspect-native-validation-required"], true);
    assert_eq!(
        document["x-ecspect-sources"],
        serde_json::to_value(plan.sources().collect::<Vec<_>>())?
    );
    if let Some(root) = std::env::var_os("ECSPECT_SCHEMA_FIXTURES") {
        let cases = serde_json::json!([
            {"input":std::str::from_utf8(good).map_err(|e|Error::Invalid(e.to_string()))?,"native":true,"schema":true},
            {"input":std::str::from_utf8(bad).map_err(|e|Error::Invalid(e.to_string()))?,"native":false,"schema":false}
        ]);
        std::fs::create_dir_all(&root)?;
        std::fs::write(
            std::path::PathBuf::from(root).join("selected_package.json"),
            format!("{{\"schema\":{exported},\"cases\":{cases}}}\n"),
        )?;
    }
    let report = plan.validate_raw(bad)?;
    assert!(!report.structure_valid());
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.source.id == "profiles/demo_profile")
    );
    Ok(())
}

#[test]
fn composition_refuses_unretained_base_imports() -> Result<(), Error> {
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let external = f.0.join("external.ncl");
    fs::write(&external, "true")?;
    // Even an unselected auxiliary cannot retain a dependency outside the base.
    fs::write(
        f.base().join("catalogue/unused.ncl"),
        format!("import \"{}\"", external.display()),
    )?;
    let output = f.0.join("candidate");
    let error = prepare(&f.base(), &f.plan(&[package])?, &output)
        .err()
        .ok_or_else(|| Error::Invalid("external base dependency accepted".into()))?;
    assert!(error.to_string().contains("import"), "{error}");
    assert!(!output.exists());
    Ok(())
}

#[test]
fn composition_preserves_base_and_installs_owned_definitions() -> Result<(), Error> {
    let f = Fixture::new()?;
    f.package("demo", "", "")?;
    f.source(
        "demo",
        "fields.ncl",
        br#"[{path="dns.ecspect.demo.flag",type="boolean",deprecated=true}]"#,
    )?;
    f.source(
        "demo",
        "object.ncl",
        br#"{name="demo",instantiated_as="demo",roles=["target"],fields=import "fields.ncl"}"#,
    )?;
    f.base_source(
        "records/preserved",
        "record",
        "preserved.ncl",
        r#"{ record="preserved", schema={format_version=1,fields={"message"={}}}}"#,
    )?;
    f.base_source("datasets/preserved","dataset_config","config.ncl",r#"{format_version=1,dataset="test.preserved",catalogue_version="V20261111",ecs_version="9.5.0",roles_populated=["target"],selections=[{kind="record",id="raw",name="preserved"}]}"#)?;
    ecspect_core::dataset::DatasetPlan::compile(
        &Catalogue::load(&f.base())?,
        "release",
        "datasets/preserved",
    )?;
    f.source("demo", "profile.ncl", br#"{name="demo_profile",requirements={format_version=1,domain="network",fields={"dns.ecspect.demo.flag"={type="boolean"}}}}"#)?;
    let package = f.manifest("demo", |text| {
        text.replace("profiles=[]", "profiles=[\"demo_profile\"]")
            .replace(
                "\"profile.ncl\"={",
                "\"profile.ncl\"={entry={id=\"profiles/demo_profile\",kind=\"profile\"},",
            )
    })?;
    let before = ecspect_core::snapshot::capture(&f.base())?;
    let output = f.0.join("candidate");
    let result = prepare(&f.base(), &f.plan(&[package])?, &output)?;
    assert_eq!(result.catalogue_version(), "V20261120.1");
    assert_eq!(result.base_fingerprint(), before.sha256);
    assert_eq!(ecspect_core::snapshot::capture(&f.base())?, before);
    let catalogue = Catalogue::load(&output)?;
    assert_eq!(
        fs::read(output.join("catalogue/config.ncl"))?,
        fs::read(f.base().join("catalogue/config.ncl"))?
    );
    let mismatch =
        ecspect_core::dataset::DatasetPlan::compile(&catalogue, "release", "datasets/preserved")
            .err()
            .ok_or_else(|| Error::Invalid("old dataset pins silently rebound".into()))?;
    assert!(mismatch.to_string().contains("version"), "{mismatch}");
    assert_eq!(catalogue.definition("release")?["version"], "V20261120.1");
    assert_eq!(catalogue.definition("release")?["predecessor"], "V20261111");
    assert_eq!(
        catalogue.definition("profiles/demo_profile")?["name"],
        "demo_profile"
    );
    assert_eq!(
        catalogue.definition("objects/extensions/demo")?["fields"][0]["path"],
        "dns.ecspect.demo.flag"
    );
    assert_eq!(
        fs::read(output.join("catalogue/preserved.ncl"))?,
        fs::read(f.base().join("catalogue/preserved.ncl"))?
    );
    assert_eq!(
        fs::read(output.join("catalogue/packages/demo/sources/sample.log"))?,
        [255, 0, 42]
    );
    assert!(output.join("composition/receipt.json").is_file());
    fs::remove_dir_all(f.0.join("acquisition"))?;
    assert_eq!(
        Catalogue::load(&output)?.definition("objects/extensions/demo")?["fields"][0]["type"],
        "boolean"
    );
    Ok(())
}

#[test]
fn composition_refuses_incorrect_ownership_and_leaves_no_output() -> Result<(), Error> {
    for (old, new) in [
        ("objects=[\"demo\"]", "objects=[\"wrong\"]"),
        ("fields=[\"dns.ecspect.demo.flag\"]", "fields=[]"),
    ] {
        let f = Fixture::new()?;
        f.package("demo", "", "")?;
        let package = f.manifest("demo", |text| text.replace(old, new))?;
        let before = ecspect_core::snapshot::capture(&f.base())?;
        let output = f.0.join("candidate");
        let error = prepare(&f.base(), &f.plan(&[package])?, &output)
            .err()
            .ok_or_else(|| Error::Invalid("incorrect ownership accepted".into()))?;
        assert!(error.to_string().contains("ownership"), "{error}");
        assert!(!output.exists());
        assert_eq!(ecspect_core::snapshot::capture(&f.base())?, before);
    }
    Ok(())
}

#[test]
fn composition_refuses_existing_or_input_destinations() -> Result<(), Error> {
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let plan = f.plan(&[package])?;
    let output = f.0.join("candidate");
    fs::create_dir(&output)?;
    fs::write(output.join("keep"), "untouched")?;
    assert!(prepare(&f.base(), &plan, &output).is_err());
    assert_eq!(fs::read_to_string(output.join("keep"))?, "untouched");
    let before = ecspect_core::snapshot::capture(&f.base())?;
    assert!(prepare(&f.base(), &plan, &f.base().join("new")).is_err());
    assert!(prepare(&f.base(), &plan, &f.0.join("acquisition/new")).is_err());
    assert_eq!(ecspect_core::snapshot::capture(&f.base())?, before);
    Ok(())
}

#[test]
fn composition_checks_native_replacement_without_removing_the_custom_field() -> Result<(), Error> {
    let f = Fixture::new()?;
    f.base_source("objects/extensions/native","extension_object","native.ncl",r#"{name="native",instantiated_as="native",roles=["target"],fields=[{path="dns.ecspect.native.flag",type="boolean"}]}"#)?;
    let package=f.package("demo","",r#"{field="dns.ecspect.demo.flag",replacement="dns.ecspect.native.flag",since="V20261120.1",reason="native field introduced",migration={kind="identity",detail="semantics still require qualification"}}"#)?;
    let output = f.0.join("candidate");
    prepare(&f.base(), &f.plan(&[package])?, &output)?;
    let catalogue = Catalogue::load(&output)?;
    assert_eq!(
        catalogue.definition("objects/extensions/demo")?["fields"][0]["deprecated"],
        true
    );
    assert_eq!(
        catalogue.definition("objects/extensions/native")?["fields"][0]["path"],
        "dns.ecspect.native.flag"
    );
    let manifest =
        ecspect_core::evaluate(&output.join("catalogue/packages/demo/manifest.ncl"), None)?;
    assert_eq!(
        manifest["deprecations"][0]["replacement"],
        "dns.ecspect.native.flag"
    );
    Ok(())
}

#[test]
fn composition_admits_ecs_targets_without_claiming_conversion_semantics() -> Result<(), Error> {
    // Deliberately synthetic declarations: matching types only admit metadata,
    // never certify that DNS evidence means container privilege or an ECS tag.
    let f = Fixture::new()?;
    let package=f.package("demo","",r#"{field="dns.ecspect.demo.flag",replacement="container.security_context.privileged",since="V20261120.1",reason="structural fixture only",migration={kind="manual",detail="meaning and conversion must be independently qualified"}}"#)?;
    prepare(&f.base(), &f.plan(&[package])?, &f.0.join("ecs_candidate"))?;
    f.source("demo","object.ncl",br#"{name="demo",instantiated_as="demo",roles=["target"],fields=[{path="dns.ecspect.demo.flag",type="keyword",deprecated=true}]}"#)?;
    let package = f.manifest("demo", |text| {
        text.replace("container.security_context.privileged", "tags")
            .replace("kind=\"manual\"", "kind=\"identity\"")
    })?;
    let output = f.0.join("array_candidate");
    let error = prepare(&f.base(), &f.plan(&[package])?, &output)
        .err()
        .ok_or_else(|| Error::Invalid("identity to array-only target accepted".into()))?;
    assert!(error.to_string().contains("cardinality"), "{error}");
    assert!(!output.exists());
    Ok(())
}

#[test]
fn composition_rejects_missing_mistyped_or_unmarked_replacements() -> Result<(), Error> {
    for case in ["missing", "mistyped", "unmarked", "future"] {
        let f = Fixture::new()?;
        if case != "missing" {
            let kind = if case == "mistyped" {
                "long"
            } else {
                "boolean"
            };
            f.base_source("objects/extensions/native","extension_object","native.ncl",&format!(r#"{{name="native",instantiated_as="native",roles=["target"],fields=[{{path="dns.ecspect.native.flag",type="{kind}"}}]}}"#))?;
        }
        let since = if case == "future" {
            "V20261121"
        } else {
            "V20261120.1"
        };
        let mut package=f.package("demo","",&format!(r#"{{field="dns.ecspect.demo.flag",replacement="dns.ecspect.native.flag",since="{since}",reason="native field",migration={{kind="manual",detail="review required"}}}}"#))?;
        if case == "unmarked" {
            package=f.source("demo","object.ncl",br#"{name="demo",instantiated_as="demo",roles=["target"],fields=[{path="dns.ecspect.demo.flag",type="boolean"}]}"#)?;
        }
        let output = f.0.join("candidate");
        assert!(
            prepare(&f.base(), &f.plan(&[package])?, &output).is_err(),
            "{case}"
        );
        assert!(!output.exists());
    }
    Ok(())
}

#[test]
fn composition_requires_explicit_dependencies_for_profile_fields() -> Result<(), Error> {
    for with_dependency in [false, true] {
        let f = Fixture::new()?;
        let a = f.package("demo", "", "")?;
        let dependency = if with_dependency {
            format!(r#"{{id="demo",version="1.0.0",manifest_sha256="{}"}}"#, a.1)
        } else {
            String::new()
        };
        f.package("second", &dependency, "")?;
        f.source("second","object.ncl",br#"{name="second",instantiated_as="second",roles=["target"],fields=[{path="dns.ecspect.second.flag",type="boolean"}]}"#)?;
        f.source("second","profile.ncl",br#"{name="second_profile",requirements={format_version=1,domain="network",fields={"dns.ecspect.demo.flag"={type="boolean"}}}}"#)?;
        let b = f.manifest("second", |text| {
            text.replace("objects/extensions/demo", "objects/extensions/second")
                .replace("objects=[\"demo\"]", "objects=[\"second\"]")
                .replace("dns.ecspect.demo.flag", "dns.ecspect.second.flag")
                .replace("profiles=[]", "profiles=[\"second_profile\"]")
                .replace(
                    "\"profile.ncl\"={",
                    "\"profile.ncl\"={entry={id=\"profiles/second_profile\",kind=\"profile\"},",
                )
        })?;
        let output = f.0.join("candidate");
        let result = prepare(&f.base(), &f.plan(&[a, b])?, &output);
        assert_eq!(result.is_ok(), with_dependency, "{:?}", result.err());
        assert_eq!(output.exists(), with_dependency);
    }
    Ok(())
}

#[test]
fn composition_rejects_entry_field_and_ancestor_collisions() -> Result<(), Error> {
    for path in ["dns.ecspect.demo.flag", "dns.ecspect.demo.flag.child"] {
        let f = Fixture::new()?;
        f.base_source("objects/extensions/base","extension_object","base.ncl",&format!(r#"{{name="base",instantiated_as="base",roles=["target"],fields=[{{path="{path}",type="boolean"}}]}}"#))?;
        let package = f.package("demo", "", "")?;
        let output = f.0.join("candidate");
        let error = prepare(&f.base(), &f.plan(&[package])?, &output)
            .err()
            .ok_or_else(|| Error::Invalid("field collision accepted".into()))?;
        assert!(error.to_string().contains("ownership"), "{error}");
        assert!(!output.exists());
    }
    let f = Fixture::new()?;
    f.base_source(
        "objects/extensions/demo",
        "extension_object",
        "existing.ncl",
        r#"{name="native",instantiated_as="native",roles=["target"],fields=[]}"#,
    )?;
    let package = f.package("demo", "", "")?;
    assert!(prepare(&f.base(), &f.plan(&[package])?, &f.0.join("candidate")).is_err());
    Ok(())
}

fn scoped_profile(domain: &str) -> String {
    format!(r#"{{name="aggregate_window",requirements={{format_version=1,domain="{domain}"}}}}"#)
}

fn package_with_scoped_profile(
    f: &Fixture,
    owner: &str,
    domain: &str,
) -> Result<(String, String), Error> {
    f.package(owner, "", "")?;
    let field = format!("dns.ecspect.{owner}.flag");
    let object = format!(
        r#"{{name="{owner}",instantiated_as="{owner}",roles=["target"],fields=[{{path="{field}",type="boolean"}}]}}"#
    );
    f.source(owner, "object.ncl", object.as_bytes())?;
    f.source(owner, "profile.ncl", scoped_profile(domain).as_bytes())?;
    f.manifest(owner, |text| {
        text.replace("objects/extensions/demo", &format!("objects/extensions/{owner}"))
            .replace(r#"objects=["demo"]"#, &format!(r#"objects=["{owner}"]"#))
            .replace("dns.ecspect.demo.flag", &field)
            .replace("profiles=[]", r#"profiles=["aggregate_window"]"#)
            .replace(r#""profile.ncl"={"#, &format!(r#""profile.ncl"={{entry={{id="profiles/{owner}/aggregate_window",kind="profile"}},"#))
    })
}

#[test]
fn composition_scopes_retained_profile_names_by_domain() -> Result<(), Error> {
    for domain in ["endpoint", "network"] {
        let f = Fixture::new()?;
        f.base_source(
            "profiles/network/aggregate_window",
            "profile",
            "network.ncl",
            &scoped_profile("network"),
        )?;
        f.base_source(
            "profiles/other/aggregate_window",
            "profile",
            "other.ncl",
            &scoped_profile(domain),
        )?;
        let package = f.package("demo", "", "")?;
        let output = f.0.join("candidate");
        let result = prepare(&f.base(), &f.plan(&[package])?, &output);
        if domain == "endpoint" {
            result?;
            assert!(output.exists());
        } else {
            let error = result
                .err()
                .ok_or_else(|| Error::Invalid("duplicate base profile accepted".into()))?;
            assert!(
                error
                    .to_string()
                    .contains("profile ownership collision: aggregate_window"),
                "{error}"
            );
            assert!(!output.exists());
        }
    }
    Ok(())
}

#[test]
fn composition_reserves_package_profile_names_across_domains() -> Result<(), Error> {
    for both_packaged in [false, true] {
        let f = Fixture::new()?;
        let mut packages = Vec::new();
        if both_packaged {
            packages.push(package_with_scoped_profile(&f, "alpha", "network")?);
        } else {
            f.base_source(
                "profiles/network/aggregate_window",
                "profile",
                "network.ncl",
                &scoped_profile("network"),
            )?;
        }
        packages.push(package_with_scoped_profile(&f, "bravo", "endpoint")?);
        let output = f.0.join("candidate");
        let error = prepare(&f.base(), &f.plan(&packages)?, &output)
            .err()
            .ok_or_else(|| Error::Invalid("package owned a conflicting profile".into()))?;
        assert!(
            error
                .to_string()
                .contains("profile ownership collision: aggregate_window"),
            "{error}"
        );
        assert!(!output.exists());
    }
    Ok(())
}

#[test]
fn composition_rejects_object_and_profile_name_collisions_with_distinct_ids() -> Result<(), Error> {
    for profile in [false, true] {
        let f = Fixture::new()?;
        let mut package = f.package("demo", "", "")?;
        if profile {
            let source = r#"{name="demo_profile",requirements={format_version=1,domain="network",fields={"source.ip"={type="ip"}}}}"#;
            f.base_source("profiles/base", "profile", "base-profile.ncl", source)?;
            f.source("demo", "profile.ncl", source.as_bytes())?;
            package = f.manifest("demo", |text| {
                text.replace("profiles=[]", "profiles=[\"demo_profile\"]")
                    .replace(
                        "\"profile.ncl\"={",
                        "\"profile.ncl\"={entry={id=\"profiles/demo_profile\",kind=\"profile\"},",
                    )
            })?;
        } else {
            f.base_source("objects/extensions/base","extension_object","base-object.ncl",r#"{name="demo",instantiated_as="demo",roles=["target"],fields=[{path="dns.ecspect.demo.other",type="boolean"}]}"#)?;
        }
        let output = f.0.join("candidate");
        let error = prepare(&f.base(), &f.plan(&[package])?, &output)
            .err()
            .ok_or_else(|| Error::Invalid("duplicate name accepted".into()))?;
        assert!(
            if profile {
                error.to_string().contains("profile ownership collision")
            } else {
                error.to_string().contains("name also declared")
            },
            "{error}"
        );
        assert!(!output.exists());
    }
    Ok(())
}
