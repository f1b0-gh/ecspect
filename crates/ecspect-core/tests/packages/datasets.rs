use super::*;
use ecspect_core::{compilation::CompilationPhase, dataset::DatasetPlan, packages::prepare};
use std::path::PathBuf;

fn candidate(f: &Fixture) -> Result<PathBuf, Error> {
    f.base_source("records/raw","record","record.ncl",r#"{record="raw",schema={format_version=1,fields={"dns.ecspect.demo.flag"={required=true,cardinality="scalar"}}}}"#)?;
    // The candidate configuration is authored explicitly before freezing the
    // base. Composition never rewrites a legacy config to follow a new release.
    f.base_source("datasets/test","dataset_config","config.ncl",r#"{format_version=1,dataset="test.packaged",catalogue_version="V20261120.1",ecs_version="9.5.0",roles_populated=["target"],selections=[{kind="record",id="raw",name="raw"}]}"#)?;
    let package=f.package("demo","",r#"{field="dns.ecspect.demo.flag",replacement="container.security_context.privileged",since="V20261120.1",reason="synthetic transition fixture",migration={kind="manual",detail="semantic conversion unqualified"}}"#)?;
    let output = f.0.join("candidate");
    prepare(&f.base(), &f.plan(&[package])?, &output)?;
    Ok(output)
}

#[test]
fn dataset_binds_verified_composition_and_nonblocking_catalogue_advisories() -> Result<(), Error> {
    let f = Fixture::new()?;
    let root = candidate(&f)?;
    let catalogue = Catalogue::load(&root)?;
    let plan = DatasetPlan::compile(&catalogue, "release", "datasets/test")?;
    let composition = plan
        .composition()
        .ok_or_else(|| Error::Invalid("missing composition provenance".into()))?;
    assert_eq!(composition.catalogue_version(), "V20261120.1");
    assert_eq!(
        plan.catalogue_advisories()[0].declaration.field,
        "dns.ecspect.demo.flag"
    );
    let report = plan.validate_raw(
        "raw",
        br#"{"event":{"dataset":"test.packaged"},"dns":{"ecspect":{"demo":{"flag":true}}}}"#,
    )?;
    assert!(report.structure_valid());
    assert_eq!(report.catalogue_advisories.len(), 1);
    assert_eq!(
        report.catalogue_advisories[0].declaration.replacement,
        "container.security_context.privileged"
    );
    assert!(serde_json::to_value(report)?["catalogue_advisories"].is_array());
    fs::write(
        root.join("catalogue/packages/demo/sources/sample.log"),
        b"changed",
    )?;
    assert!(DatasetPlan::compile(&catalogue, "release", "datasets/test").is_err());
    Ok(())
}

#[test]
fn dataset_observer_cannot_change_and_restore_non_nickel_package_inputs() -> Result<(), Error> {
    let f = Fixture::new()?;
    let root = candidate(&f)?;
    let path = root.join("catalogue/packages/demo/sources/sample.log");
    let original = fs::read(&path)?;
    let mut reached = Vec::new();
    let mut write_error = None;
    let result = DatasetPlan::compile_with_observer(
        &Catalogue::load(&root)?,
        "release",
        "datasets/test",
        &mut |progress| {
            reached.push(progress.phase);
            let outcome = match progress.phase {
                CompilationPhase::Inputs => fs::write(&path, b"weakened witness"),
                CompilationPhase::Names => fs::write(&path, &original),
                _ => Ok(()),
            };
            if let Err(error) = outcome {
                write_error = Some(error);
            }
        },
    );
    if let Some(error) = write_error {
        return Err(error.into());
    }
    assert!(result.is_err());
    assert_eq!(reached, [CompilationPhase::Inputs]);
    Ok(())
}

#[test]
fn direct_selection_requires_verified_package_provenance() -> Result<(), Error> {
    use ecspect_core::validation::{Selection, ValidationPlan};
    let f = Fixture::new()?;
    let root = candidate(&f)?;
    let catalogue = Catalogue::load(&root)?;
    let selection = Selection::Record {
        definition: "records/raw".into(),
    };
    let plan = ValidationPlan::compile(&catalogue, &selection)?;
    assert!(plan.composition().is_some());
    fs::write(
        root.join("catalogue/packages/demo/sources/sample.log"),
        b"changed",
    )?;
    assert!(ValidationPlan::compile(&catalogue, &selection).is_err());
    Ok(())
}

#[test]
fn dataset_batches_share_provenance_and_contracts_refuse_different_compositions()
-> Result<(), Error> {
    use ecspect_core::dataset::SourceContracts;
    let f = Fixture::new()?;
    f.base_source("datasets/other", "dataset_config", "other.ncl", r#"{format_version=1,dataset="test.other",catalogue_version="V20261120.1",ecs_version="9.5.0",roles_populated=["target"],selections=[{kind="record",id="raw",name="raw"}]}"#)?;
    let root = candidate(&f)?;
    let catalogue = Catalogue::load(&root)?;
    let mut batch =
        DatasetPlan::compile_many(&catalogue, "release", &["datasets/test", "datasets/other"])?;
    let first = batch[0]
        .composition()
        .ok_or_else(|| Error::Invalid("missing composition".into()))?;
    let second = batch[1]
        .composition()
        .ok_or_else(|| Error::Invalid("missing composition".into()))?;
    assert!(std::ptr::eq(first, second));
    let single = DatasetPlan::compile(&catalogue, "release", "datasets/test")?;
    assert_eq!(batch[0].source_fingerprint(), single.source_fingerprint());
    SourceContracts::new(Some(&batch))?;
    // Only a comment in the retained original changes: the published Nickel
    // catalogue and release still coincide, but their base evidence does not.
    let manifest = f.base().join("catalogue/manifest.ncl");
    fs::write(
        &manifest,
        format!(
            "# distinct retained provenance\n{}",
            fs::read_to_string(&manifest)?
        ),
    )?;
    let raw = fs::read(f.0.join("acquisition/demo/manifest.ncl"))?;
    let plan = f.plan(&[("demo/manifest.ncl".into(), hash(&raw))])?;
    let other_root = f.0.join("other_candidate");
    prepare(&f.base(), &plan, &other_root)?;
    let other = DatasetPlan::compile(&Catalogue::load(&other_root)?, "release", "datasets/other")?;
    assert_eq!(
        batch[0].catalogue_fingerprint(),
        other.catalogue_fingerprint()
    );
    assert_ne!(batch[1].source_fingerprint(), other.source_fingerprint());
    batch[1] = other;
    assert!(SourceContracts::new(Some(&batch)).is_err());
    Ok(())
}

#[test]
fn dataset_cannot_select_an_uncomposed_release_for_package_fields() -> Result<(), Error> {
    let f = Fixture::new()?;
    let release = fs::read_to_string(f.base().join("catalogue/release.ncl"))?;
    f.base_source("release_old", "release", "release-old.ncl", &release)?;
    f.base_source(
        "release_alias",
        "release",
        "release-alias.ncl",
        &release.replace("V20261111", "V20261120.1"),
    )?;
    f.base_source("datasets/old", "dataset_config", "old.ncl", r#"{format_version=1,dataset="test.old",catalogue_version="V20261111",ecs_version="9.5.0",roles_populated=["target"],selections=[{kind="record",id="raw",name="raw"}]}"#)?;
    let root = candidate(&f)?;
    let catalogue = Catalogue::load(&root)?;
    let refusals = [
        DatasetPlan::compile(&catalogue, "release_old", "datasets/old")
            .err()
            .map(|e| e.to_string()),
        DatasetPlan::compile(&catalogue, "release_alias", "datasets/test")
            .err()
            .map(|e| e.to_string()),
    ];
    assert!(
        refusals.iter().all(|error| error
            .as_ref()
            .is_some_and(|e| e.contains("composition release"))),
        "{refusals:?}"
    );
    let candidate = DatasetPlan::compile(&catalogue, "release", "datasets/test")?;
    assert!(candidate.validate_raw("raw", br#"{"event":{"dataset":"test.packaged"},"dns":{"ecspect":{"demo":{"flag":true}}}}"#)?.structure_valid());
    Ok(())
}

#[test]
fn flat_policy_combines_ecs_domains_selected_custom_and_dataset_identity() -> Result<(), Error> {
    use ecspect_core::{
        raw_document::KeyBoundary,
        validation::{Selection, ValidationPlan},
    };
    let f = Fixture::new()?;
    let root = candidate(&f)?;
    let catalogue = Catalogue::load(&root)?;
    let plan = ValidationPlan::compile(
        &catalogue,
        &Selection::Record {
            definition: "records/raw".into(),
        },
    )?;
    let policy = plan.flat_key_policy()?;
    for path in [
        "dns.ecspect.demo.flag",
        "ecspect.class",
        "ecspect.activity",
        "event.kind",
        "event.dataset",
    ] {
        assert_eq!(policy.boundary(path), Some(KeyBoundary::Leaf), "{path}");
    }
    assert_eq!(policy.boundary("dns.ecspect.other.flag"), None);
    let selected = plan.with_flat_keys()?;
    let another_dataset = br#"{"dns.ecspect.demo.flag":true,"event.dataset":"another.source"}"#;
    assert!(
        selected
            .prepare(another_dataset)?
            .report()
            .structure_valid()
    );
    assert!(
        !selected
            .prepare(br#"{"dns.ecspect.demo.flag":true,"event.dataset":42}"#)?
            .report()
            .structure_valid()
    );
    let dataset = DatasetPlan::compile(&catalogue, "release", "datasets/test")?;
    let policy = dataset.flat_key_policy("raw")?;
    assert_eq!(policy.boundary("event.dataset"), Some(KeyBoundary::Leaf));
    assert_eq!(
        policy.boundary("dns.ecspect.demo.flag"),
        Some(KeyBoundary::Leaf)
    );
    assert!(dataset.flat_key_policy("unknown").is_err());
    let bound = dataset.with_flat_keys("raw")?;
    let mismatch = bound.prepare(another_dataset)?;
    assert!(!mismatch.report().structure_valid());
    assert!(
        mismatch
            .report()
            .diagnostics
            .iter()
            .any(|d| d.diagnostic.code == "dataset")
    );
    assert!(
        bound
            .prepare(br#"{"dns.ecspect.demo.flag":true,"event.dataset":"test.packaged"}"#)?
            .report()
            .structure_valid()
    );
    assert!(dataset.validate_raw("raw", br#"{"event":{"dataset":"test.packaged"},"dns":{"ecspect":{"demo":{"flag":true}}}}"#)?.structure_valid());
    Ok(())
}

#[test]
fn flat_prepared_dataset_keeps_canonical_validation_and_custom_identity() -> Result<(), Error> {
    use ecspect_core::validation::{Selection, ValidationPlan};
    let f = Fixture::new()?;
    let root = candidate(&f)?;
    let catalogue = Catalogue::load(&root)?;
    let dataset = DatasetPlan::compile(&catalogue, "release", "datasets/test")?;
    let compatible = dataset.with_flat_keys("raw")?;
    assert!(dataset.with_flat_keys("unknown").is_err());
    let nested =
        br#"{"event":{"dataset":"test.packaged"},"dns":{"ecspect":{"demo":{"flag":true}}}}"#;
    let expected = serde_json::to_value(dataset.validate_raw("raw", nested)?)?;
    for raw in [
        nested.as_slice(),
        br#"{"event.dataset":"test.packaged","dns.ecspect.demo.flag":true}"#,
        br#"{"event.dataset":"test.packaged","dns":{"ecspect.demo.flag":true}}"#,
    ] {
        let prepared = compatible.prepare(raw)?;
        assert_eq!(prepared.adapted().original_bytes(), raw);
        assert_eq!(serde_json::to_value(prepared.report())?, expected);
        assert!(prepared.document().root().get("container").is_none());
        assert_eq!(
            prepared.document().write_compact()?,
            r#"{"dns":{"ecspect":{"demo":{"flag":true}}},"event":{"dataset":"test.packaged"}}"#
        );
    }
    for (nested, flat) in [
        (
            r#"{"event":{"dataset":"wrong"},"dns":{"ecspect":{"demo":{"flag":true}}}}"#,
            r#"{"event.dataset":"wrong","dns.ecspect.demo.flag":true}"#,
        ),
        (
            r#"{"event":{"dataset":"test.packaged"}}"#,
            r#"{"event.dataset":"test.packaged"}"#,
        ),
        (
            r#"{"ecspect":{"class":"network_event"},"event":{"dataset":"test.packaged"},"dns":{"ecspect":{"demo":{"flag":true}}}}"#,
            r#"{"ecspect.class":"network_event","event.dataset":"test.packaged","dns.ecspect.demo.flag":true}"#,
        ),
    ] {
        let ordinary = dataset.validate_raw("raw", nested.as_bytes())?;
        assert!(!ordinary.structure_valid());
        let prepared = compatible.prepare(flat.as_bytes())?;
        assert_eq!(
            serde_json::to_value(prepared.report())?,
            serde_json::to_value(ordinary)?
        );
    }
    let plan = ValidationPlan::compile(
        &catalogue,
        &Selection::Record {
            definition: "records/raw".into(),
        },
    )?;
    let compatible = plan.with_flat_keys()?;
    let prepared = compatible.prepare(br#"{"dns.ecspect.demo.flag":true}"#)?;
    assert!(prepared.report().structure_valid());
    assert!(
        !plan
            .validate_raw(br#"{"dns.ecspect.demo.flag":true}"#)?
            .structure_valid()
    );
    assert!(
        compatible
            .prepare(br#"{"dns.ecspect.demo.flag":true,"dns":{"ecspect":{"demo":{"flag":true}}}}"#)
            .is_err()
    );
    Ok(())
}

#[test]
fn flat_prepared_event_preserves_class_profile_alternatives_and_reference_occurrences()
-> Result<(), Error> {
    use ecspect_core::validation::{Selection, ValidationPlan};
    let f = Fixture::new()?;
    f.base_source("events/network","event","event.ncl",r#"{class="network_event",domain="network",compatible_event_category=["network"],activities=[{name="observed"}],schema={format_version=1,fields={message={cardinality="scalar"},"dns.answers"={fields={data={}}}},record_references={answer={source="message",target="dns.answers",requires=["data"]}}}}"#)?;
    f.base_source("profiles/network","profile","profile.ncl",r#"{name="network",classes=["network_event"],requirements={format_version=2,domain="network",fields={"event.action"={type="keyword"}},any_of=[{"source.ip"={type="ip"}},{"user.name"={type="keyword"}}]}}"#)?;
    let catalogue = Catalogue::load(&f.base())?;
    let plan = ValidationPlan::compile(
        &catalogue,
        &Selection::Event {
            definition: "events/network".into(),
            activity: "observed".into(),
            profiles: vec!["profiles/network".into()],
        },
    )?;
    let compatible = plan.with_flat_keys()?;
    for (class, user, reference, accepted) in [
        ("network_event", "root", "/dns/answers/0", true),
        ("wrong", "root", "/dns/answers/0", false),
        ("network_event", "", "/dns/answers/0", false),
        ("network_event", "root", "/dns/answers/1", false),
    ] {
        let nested = serde_json::to_vec(
            &serde_json::json!({"ecspect":{"class":class,"activity":"observed"},"event":{"action":"observed","category":["network"]},"user":{"name":user},"message":reference,"dns":{"answers":[{"data":"a"},{"data":["b"]}]}}),
        )?;
        let flat = serde_json::to_vec(
            &serde_json::json!({"ecspect.class":class,"ecspect.activity":"observed","event.action":"observed","event.category":["network"],"user.name":user,"message":reference,"dns.answers":[{"data":"a"},{"data":["b"]}]}),
        )?;
        let ordinary = plan.validate_raw(&nested)?;
        assert_eq!(
            ordinary.structure_valid(),
            accepted,
            "{class}, {user}, {reference}: {:?}",
            ordinary.diagnostics
        );
        let prepared = compatible.prepare(&flat)?;
        assert_eq!(
            serde_json::to_value(prepared.report())?,
            serde_json::to_value(ordinary)?
        );
    }
    Ok(())
}

#[test]
fn flat_publication_uses_validated_canonical_and_refuses_unsupported_output() -> Result<(), Error> {
    use ecspect_core::{
        elastic::Plan,
        validation::{Selection, ValidationPlan},
    };
    use serde_json::json;
    let f = Fixture::new()?;
    f.base_source("records/raw","record","record.ncl",r#"{record="raw",schema={format_version=1,fields={"@timestamp"={required=true,cardinality="scalar"},"ecs.version"={required=true,cardinality="scalar"},"process.pid"={required=true,cardinality="scalar",minimum=0},labels={dictionary_values="string",cardinality="scalar"}}}}"#)?;
    let plan = ValidationPlan::compile(
        &Catalogue::load(&f.base())?,
        &Selection::Record {
            definition: "records/raw".into(),
        },
    )?;
    let compatible = plan.with_flat_keys()?;
    let destination = Plan::from_definition(
        json!({"id":"flat-key-publication","ecs_version":"9.5.0","correspondences":{},"fields":[
            {"path":"@timestamp","kind":"date","scope":"ecs","required":true,"many":false},
            {"path":"ecs.version","kind":"keyword","scope":"ecs","required":true,"many":false},
            {"path":"process.pid","kind":"long","scope":"ecs","required":true,"many":false}
        ]}),
    )?;
    for number in ["9007199254740993", "1e1"] {
        let raw = format!(
            r#"{{"@timestamp":"2026-11-20T00:00:00.000Z","ecs.version":"9.5.0","process.pid":{number}}}"#
        );
        let prepared = compatible.prepare(raw.as_bytes())?;
        assert!(prepared.report().structure_valid());
        assert!(
            destination
                .bulk_create_raw("logs-test", "id", raw.as_bytes())
                .is_err()
        );
        let bulk = destination.bulk_create_prepared("logs-test", "id", &prepared)?;
        let lines: Vec<_> = bulk.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(bulk.ends_with('\n'));
        assert_eq!(lines[1], prepared.document().write_compact()?);
        assert_eq!(
            lines[1],
            format!(
                r#"{{"@timestamp":"2026-11-20T00:00:00.000Z","ecs":{{"version":"9.5.0"}},"process":{{"pid":{number}}}}}"#
            )
        );
    }
    // Exact native integers whose floating spelling is not a safe destination
    // integer token must not pass solely because Value can rewrite them.
    for number in [
        "9007199254740993e0".to_string(),
        "1000000000000000100.0".into(),
        format!("0e{}", "0".repeat(1001)),
    ] {
        let raw = format!(
            r#"{{"@timestamp":"2026-11-20T00:00:00.000Z","ecs.version":"9.5.0","process.pid":{number}}}"#
        );
        let prepared = compatible.prepare(raw.as_bytes())?;
        assert!(prepared.report().structure_valid());
        assert!(
            destination
                .bulk_create_prepared("logs-test", "id", &prepared)
                .is_err(),
            "unsafe destination token: {number}"
        );
    }
    // Native minimum is stricter than this destination: ignoring the source
    // validation report would publish a structurally rejected event.
    let prepared = compatible.prepare(
        br#"{"@timestamp":"2026-11-20T00:00:00.000Z","ecs.version":"9.5.0","process.pid":-1}"#,
    )?;
    assert!(!prepared.report().structure_valid());
    assert!(
        destination
            .bulk_create_prepared("logs-test", "id", &prepared)
            .is_err()
    );
    for extra in [
        r#", "labels.a.b":"literal""#,
        r#", "extra":1.2345678901234567890123456789"#,
    ] {
        let raw = format!(
            r#"{{"@timestamp":"2026-11-20T00:00:00.000Z","ecs.version":"9.5.0","process.pid":42{extra}}}"#
        );
        let prepared = compatible.prepare(raw.as_bytes())?;
        assert!(prepared.report().structure_valid());
        assert!(
            destination
                .bulk_create_prepared("logs-test", "id", &prepared)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn flat_publication_checks_every_numeric_array_item() -> Result<(), Error> {
    use ecspect_core::{
        elastic::Plan,
        validation::{Selection, ValidationPlan},
    };
    use serde_json::json;
    let f = Fixture::new()?;
    f.base_source("objects/extensions/numbers","extension_object","numbers.ncl",r#"{name="numbers",instantiated_as="numbers",roles=["target"],fields=[{path="ecspect.target.numbers.values",type="long"}]}"#)?;
    f.base_source("records/raw","record","record.ncl",r#"{record="raw",schema={format_version=1,fields={"@timestamp"={required=true,cardinality="scalar"},"ecs.version"={required=true,cardinality="scalar"},"ecspect.target.numbers.values"={required=true,cardinality="array"}}}}"#)?;
    let plan = ValidationPlan::compile(
        &Catalogue::load(&f.base())?,
        &Selection::Record {
            definition: "records/raw".into(),
        },
    )?;
    let compatible = plan.with_flat_keys()?;
    let destination = Plan::from_definition(
        json!({"id":"flat-key-array-publication","ecs_version":"9.5.0","correspondences":{},"custom_namespaces":["ecspect"],"fields":[
            {"path":"@timestamp","kind":"date","scope":"ecs","required":true,"many":false},
            {"path":"ecs.version","kind":"keyword","scope":"ecs","required":true,"many":false},
            {"path":"ecspect.target.numbers.values","kind":"long","scope":"custom","required":true,"many":true}
        ]}),
    )?;
    for (numbers, accepted) in [
        ("42,9007199254740993", true),
        ("42,1e1", true),
        ("42,9007199254740992e0", true),
        ("42,-9223372036854775808.0", true),
        ("42,9007199254740993e0", false),
        ("42,9223372036854775807e0", false),
    ] {
        let raw = format!(
            r#"{{"@timestamp":"2026-11-20T00:00:00.000Z","ecs.version":"9.5.0","ecspect.target.numbers.values":[{numbers}]}}"#
        );
        let prepared = compatible.prepare(raw.as_bytes())?;
        assert!(prepared.report().structure_valid());
        assert_eq!(
            destination
                .bulk_create_prepared("logs-test", "id", &prepared)
                .is_ok(),
            accepted,
            "{numbers}"
        );
    }
    Ok(())
}

#[test]
fn native_mapping_preserves_custom_deprecation_and_composition_identity() -> Result<(), Error> {
    use ecspect_core::elastic::NativeMapping;
    let f = Fixture::new()?;
    let root = candidate(&f)?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&root)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let composition = dataset
        .composition()
        .ok_or_else(|| Error::Invalid("missing composition".into()))?;
    let meta = &mapping.index_body()["mappings"]["_meta"];
    assert_eq!(meta["composition_sha256"], composition.fingerprint()?);
    assert_eq!(
        meta["catalogue_advisories"],
        serde_json::to_value(dataset.catalogue_advisories())?
    );
    assert_eq!(
        meta["catalogue_advisories"][0]["declaration"]["replacement"],
        "container.security_context.privileged"
    );
    let mut field = &mapping.index_body()["mappings"];
    for part in ["dns", "ecspect", "demo", "flag"] {
        field = &field["properties"][part];
    }
    assert_eq!(field["type"], "boolean");
    let base = dataset
        .base_plan("raw")
        .ok_or_else(|| Error::Invalid("missing base".into()))?;
    let selected = NativeMapping::from_selection(base)?;
    assert_eq!(
        selected.index_body()["mappings"]["_meta"]["composition_sha256"],
        composition.fingerprint()?
    );
    assert_eq!(
        selected.index_body()["mappings"]["_meta"]["catalogue_advisories"],
        meta["catalogue_advisories"]
    );
    assert!(dataset.validate_raw("raw",br#"{"event":{"dataset":"test.packaged"},"dns":{"ecspect":{"demo":{"flag":true}}}}"#)?.structure_valid());
    assert!(!dataset.validate_raw("raw",br#"{"event":{"dataset":"test.packaged"},"dns":{"ecspect":{"demo":{"flag":"true"}}}}"#)?.structure_valid());
    Ok(())
}

#[test]
fn analytical_descriptor_preserves_custom_deprecation_without_migrating_values() -> Result<(), Error>
{
    use ecspect_core::analytics::DatasetDescriptor;
    let f = Fixture::new()?;
    let root = candidate(&f)?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&root)?, "release", "datasets/test")?;
    let descriptor = DatasetDescriptor::from_dataset(&dataset)?;
    let document: serde_json::Value = serde_json::from_slice(descriptor.bytes())?;
    let composition = dataset
        .composition()
        .ok_or_else(|| Error::Invalid("missing composition".into()))?;
    assert_eq!(document["composition_sha256"], composition.fingerprint()?);
    assert_eq!(document["packages"].as_array().map(Vec::len), Some(1));
    assert_eq!(document["packages"][0]["id"], "demo");
    assert_eq!(document["packages"][0]["version"], "1.0.0");
    assert_eq!(
        document["packages"][0]["manifest_sha256"],
        composition.packages()[0].manifest_sha256
    );
    let notice = &document["catalogue_advisories"][0];
    assert_eq!(notice["package"], "demo");
    assert_eq!(notice["declaration"]["field"], "dns.ecspect.demo.flag");
    assert_eq!(
        notice["declaration"]["replacement"],
        "container.security_context.privileged"
    );
    assert_eq!(
        notice["declaration"]["reason"],
        "synthetic transition fixture"
    );
    assert_eq!(notice["declaration"]["migration"]["kind"], "manual");
    assert_eq!(
        notice["declaration"]["migration"]["detail"],
        "semantic conversion unqualified"
    );
    assert_eq!(
        document["fields"]["dns.ecspect.demo.flag"]["native_type"],
        "boolean"
    );
    assert!(
        document["fields"]
            .get("container.security_context.privileged")
            .is_none()
    );
    let raw = br#"{"event":{"dataset":"test.packaged"},"dns":{"ecspect":{"demo":{"flag":true}}}}"#;
    assert!(dataset.validate_raw("raw", raw)?.structure_valid());
    let mut changed = document;
    changed["catalogue_advisories"][0]["declaration"]["migration"]["kind"] =
        serde_json::json!("automatic");
    assert!(
        descriptor
            .verify_blob(descriptor.fingerprint(), &serde_json::to_vec(&changed)?)
            .is_err()
    );
    eprintln!("packaged_descriptor_bytes={}", descriptor.bytes().len());
    Ok(())
}
