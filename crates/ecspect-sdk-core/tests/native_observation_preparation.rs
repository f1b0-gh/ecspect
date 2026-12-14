//! Exercises the actual SDK export after integration into the actual core.
#![forbid(unsafe_code)]
pub use ecspect_sdk_core::analytics::observations;
mod tests {
    use super::observations::{
        ObservationSource, PreparationError, PreparationPlan, StorageLimits,
    };
    use ecspect_core::{
        catalogue::Catalogue, dataset::DatasetPlan, observables::Registry,
        raw_document::RawDocument,
    };
    use std::{error::Error, fs, path::PathBuf, sync::OnceLock};
    type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

    struct Plans {
        dataset: DatasetPlan,
        registry: Registry,
        foreign: Registry,
    }
    fn plans() -> Result<&'static Plans> {
        static PLANS: OnceLock<std::result::Result<Plans, String>> = OnceLock::new();
        PLANS
            .get_or_init(|| compile().map_err(|e| e.to_string()))
            .as_ref()
            .map_err(|e| std::io::Error::other(e.clone()).into())
    }

    // Adapted from native_analytics_descriptor.rs and observable_registry.rs, with
    // the real Nickel compiler, ECS reference and source-bound registry admission.
    fn compile() -> Result<Plans> {
        let parent =
            PathBuf::from(std::env::var_os("ECSPECT_TEST_RUN").ok_or("test root required")?);
        let root = parent.join(format!("observation-preparation-{}", std::process::id()));
        fs::create_dir(&root)?;
        for part in ["catalogue", "reference/ecs", "correspondences"] {
            fs::create_dir_all(root.join(part))?;
        }
        let core = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ecspect-core");
        for name in [
            "ecs/9.5.0.ncl",
            "compatibility-policy.ncl",
            "field-policy.ncl",
            "lexical-policy.ncl",
        ] {
            fs::copy(
                core.join("reference").join(name),
                root.join("reference").join(name),
            )?;
        }
        fs::write(
            root.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[
      {id="release",kind="release",module="release.ncl"},
      {id="datasets/test",kind="dataset_config",module="config.ncl"},
      {id="records/raw",kind="record",module="record.ncl"},
      {id="observables",kind="observables",module="observables.ncl"}]}"#,
        )?;
        fs::write(
            root.join("catalogue/release.ncl"),
            r#"{format_version=2,version="V20261111",stage="candidate",predecessor="V20261031.1",ecs={version="9.5.0",sha256="bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4"},ocsf={version="1.9.0",sha256="b124383abb10ae01eaceae29e3ef19b94a032283506302c5360397192bc011ed"},alignment="in_progress",notes={summary="fixture",scope=["selected structure"],changes=["native plans"],compatibility={status="unassessed",detail="no semantic claim"},migration=[],exceptions=[{scope="OCSF",disposition="pending",reason="not qualified",impact="no equivalence claim"}]}}"#,
        )?;
        fs::write(
            root.join("catalogue/config.ncl"),
            r#"{format_version=1,dataset="test.raw",catalogue_version="V20261111",ecs_version="9.5.0",roles_populated=[],selections=[{kind="record",id="raw",name="raw"}]}"#,
        )?;
        fs::write(
            root.join("catalogue/record.ncl"),
            r#"{record="raw",schema={format_version=1,fields={
      "event.action"={required=true,cardinality="scalar"},
      "process.pid"={cardinality="scalar",minimum=0},
      "dns.answers"={cardinality="array",fields={name={},data={}}}}}}"#,
        )?;
        let definitions = r#"{format_version=1,observables={
      pid={description="original",value_type="integer",role="observed",fields=[{path="process.pid",owner="process"}]},
      name={value_type="string",fields=[{path="dns.answers.name",owner="dns.answers"}]},
      data={value_type="string",fields=[{path="dns.answers.data",owner="dns.answers"}]},
      answer={required_observables=["name","data"],linked_fields=[{name="dns.answers.name",data="dns.answers.data"}]}}}"#;
        fs::write(root.join("catalogue/observables.ncl"), definitions)?;
        let catalogue = Catalogue::load(&root)?;
        let dataset = DatasetPlan::compile(&catalogue, "release", "datasets/test")?;
        let registry = Registry::compile(&catalogue)?;
        fs::write(
            root.join("catalogue/observables.ncl"),
            definitions.replace("original", "changed"),
        )?;
        let foreign = Registry::compile(&Catalogue::load(&root)?)?;
        fs::remove_dir_all(&root)?;
        Ok(Plans {
            dataset,
            registry,
            foreign,
        })
    }
    fn source() -> Result<ObservationSource> {
        Ok(ObservationSource::new("tenant", "producer", "offset-42")?)
    }
    const PID: &[u8] = br#"{"event":{"dataset":"test.raw","action":"observed","id":"event-1"},"process":{"pid":9007199254740993.0}}"#;
    const DNS: &[u8] = br#"{"event":{"dataset":"test.raw","action":"observed"},"dns":{"answers":[{"name":"a","data":"1"},{"name":"b","data":"2"}]}}"#;

    #[test]
    fn exact_values_and_source_bound_records_survive_source_removal() -> Result {
        let p = plans()?;
        let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
        let doc = RawDocument::parse(PID)?;
        let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
        assert_eq!(batch.records().len(), 1);
        let row = &batch.records()[0];
        let value = RawDocument::parse(row.bytes())?;
        let body = value.root();
        let number = body
            .get("occurrence")
            .and_then(|n| n.get("components"))
            .and_then(|n| n.get("pid"))
            .and_then(|n| n.items())
            .and_then(|mut i| i.next())
            .and_then(|n| n.get("value"))
            .ok_or("missing value")?;
        assert_eq!(number.number_token(), Some("9007199254740993.0"));
        assert_eq!(
            body.get("semantics").and_then(|n| n.string()),
            Some("not_evaluated")
        );
        assert_eq!(
            body.get("registry_sha256").and_then(|n| n.string()),
            Some(p.registry.fingerprint())
        );
        assert_eq!(
            body.get("descriptor_sha256").and_then(|n| n.string()),
            Some(plan.descriptor().fingerprint())
        );
        assert_eq!(batch.plan_fingerprint(), plan.fingerprint());
        assert!(batch.diagnostics().is_empty());
        plan.descriptor()
            .verify_blob(plan.descriptor().fingerprint(), plan.descriptor().bytes())?;
        row.verify_readback(row.id(), row.bytes())?;
        for (id, bytes) in [("wrong", row.bytes()), (row.id(), b"{}".as_slice())] {
            assert!(matches!(
                row.verify_readback(id, bytes),
                Err(PreparationError::ReadbackMismatch)
            ));
        }
        let mut different = row.bytes().to_vec();
        different.push(b' ');
        assert!(row.verify_readback(row.id(), &different).is_err());
        Ok(())
    }

    #[test]
    fn replay_is_stable_but_distinct_source_occurrences_and_tenants_are_not_merged() -> Result {
        let p = plans()?;
        let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
        let doc = RawDocument::parse(PID)?;
        let first = plan.prepare(&source()?, &doc, StorageLimits::default())?;
        let replay = plan.prepare(&source()?, &doc, StorageLimits::default())?;
        assert_eq!(first.records()[0].id(), replay.records()[0].id());
        assert_eq!(first.records()[0].bytes(), replay.records()[0].bytes());
        for (tenant, producer, occurrence) in [
            ("other", "producer", "offset-42"),
            ("tenant", "other", "offset-42"),
            ("tenant", "producer", "offset-43"),
        ] {
            let next = plan.prepare(
                &ObservationSource::new(tenant, producer, occurrence)?,
                &doc,
                StorageLimits::default(),
            )?;
            assert_ne!(first.records()[0].id(), next.records()[0].id());
        }
        Ok(())
    }

    #[test]
    fn composite_records_keep_each_owner_without_cartesian_pairs() -> Result {
        let p = plans()?;
        let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
        let doc = RawDocument::parse(DNS)?;
        let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
        assert_eq!(batch.records().len(), 2);
        for (i, (name, data)) in [("a", "1"), ("b", "2")].into_iter().enumerate() {
            let value = RawDocument::parse(batch.records()[i].bytes())?;
            let row = value.root().get("occurrence").ok_or("occurrence absent")?;
            assert_eq!(
                row.get("owner").and_then(|v| v.string()),
                Some(format!("/dns/answers/{i}").as_str())
            );
            let components = row.get("components").ok_or("components absent")?;
            for (component, expected) in [("name", name), ("data", data)] {
                let atom = components
                    .get(component)
                    .and_then(|v| v.at(0))
                    .ok_or("atom absent")?;
                assert_eq!(atom.get("value").and_then(|v| v.string()), Some(expected));
            }
            let data_atom = components
                .get("data")
                .and_then(|v| v.at(0))
                .ok_or("data atom absent")?;
            assert_eq!(
                data_atom.get("path").and_then(|v| v.string()),
                Some(format!("/dns/answers/{i}/data").as_str())
            );
            assert_eq!(
                row.get("alternative").and_then(|v| v.number_token()),
                Some("0")
            );
        }
        assert_ne!(batch.records()[0].id(), batch.records()[1].id());
        Ok(())
    }

    #[test]
    fn dataset_refusals_precede_extraction_and_keep_field_diagnostics() -> Result {
        let p = plans()?;
        let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
        for raw in [
            br#"{"event":{"dataset":"test.raw","action":"seen"},"process":{"pid":-1}}"#.as_slice(),
            br#"{"event":{"dataset":"wrong","action":"seen"},"process":{"pid":42}}"#,
            br#"{"event":{"dataset":"test.raw"},"process":{"pid":42}}"#,
        ] {
            let doc = RawDocument::parse(raw)?;
            let limits = StorageLimits {
                extraction: ecspect_core::observables::extract::ExtractionLimits {
                    visits: 1,
                    ..Default::default()
                },
                ..Default::default()
            };
            let result = plan.prepare(&source()?, &doc, limits);
            assert!(
                matches!(result, Err(PreparationError::EventRefused(ref ds)) if !ds.is_empty() && ds.iter().all(|d| !d.source.is_empty() && !d.diagnostic.path.is_empty()))
            );
        }
        Ok(())
    }

    #[test]
    fn mismatched_snapshot_unknown_selection_and_duplicate_names_are_refused() -> Result {
        let p = plans()?;
        assert!(matches!(
            PreparationPlan::new(&p.dataset, &p.foreign, "raw", &["pid"]),
            Err(PreparationError::Invalid(_))
        ));
        assert!(PreparationPlan::new(&p.dataset, &p.registry, "absent", &["pid"]).is_err());
        for names in [&["missing"][..], &["pid", "pid"][..]] {
            assert!(PreparationPlan::new(&p.dataset, &p.registry, "raw", names).is_err());
        }
        let a = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer", "pid"])?;
        let b = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid", "answer"])?;
        let c = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
        assert_eq!(a.fingerprint(), b.fingerprint());
        assert_ne!(a.fingerprint(), c.fingerprint());
        Ok(())
    }

    #[test]
    fn record_and_total_byte_boundaries_refuse_the_whole_preparation() -> Result {
        let p = plans()?;
        let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
        let doc = RawDocument::parse(DNS)?;
        let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
        let total = batch.records().iter().map(|r| r.bytes().len()).sum();
        let largest = batch
            .records()
            .iter()
            .map(|r| r.bytes().len())
            .max()
            .ok_or("no records")?;
        assert_eq!(batch.encoded_bytes(), total);
        let exact = StorageLimits {
            records: 2,
            record_bytes: largest,
            total_bytes: total,
            ..Default::default()
        };
        assert_eq!(plan.prepare(&source()?, &doc, exact)?.records().len(), 2);
        for limits in [
            StorageLimits {
                records: 1,
                ..exact
            },
            StorageLimits {
                record_bytes: largest - 1,
                ..exact
            },
            StorageLimits {
                total_bytes: total - 1,
                ..exact
            },
        ] {
            assert!(matches!(
                plan.prepare(&source()?, &doc, limits),
                Err(PreparationError::Limit(_))
            ));
        }
        Ok(())
    }

    #[test]
    fn source_tokens_and_budget_escalation_are_refused() -> Result {
        for bad in ["", "\n", &"a".repeat(257)] {
            assert!(ObservationSource::new(bad, "producer", "id").is_err());
            assert!(ObservationSource::new("tenant", bad, "id").is_err());
            assert!(ObservationSource::new("tenant", "producer", bad).is_err());
        }
        ObservationSource::new(&"a".repeat(256), "producer", "id")?;
        let p = plans()?;
        let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
        let doc = RawDocument::parse(PID)?;
        for limits in [
            StorageLimits {
                records: usize::MAX,
                ..Default::default()
            },
            StorageLimits {
                record_bytes: usize::MAX,
                ..Default::default()
            },
            StorageLimits {
                total_bytes: usize::MAX,
                ..Default::default()
            },
            StorageLimits {
                extraction: ecspect_core::observables::extract::ExtractionLimits {
                    visits: usize::MAX,
                    ..Default::default()
                },
                ..Default::default()
            },
        ] {
            assert!(matches!(
                plan.prepare(&source()?, &doc, limits),
                Err(PreparationError::Invalid(_))
            ));
        }
        Ok(())
    }

    #[test]
    fn empty_and_incomplete_extraction_remain_distinguishable() -> Result {
        let p = plans()?;
        let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
        let empty = RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"seen"}}"#)?;
        let batch = plan.prepare(&source()?, &empty, StorageLimits::default())?;
        assert!(batch.records().is_empty());
        assert!(batch.diagnostics().is_empty());
        let ambiguous = RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"seen"},"dns":{"answers":[{"name":["a","b"],"data":"1"}]}}"#)?;
        let batch = plan.prepare(&source()?, &ambiguous, StorageLimits::default())?;
        assert!(batch.records().is_empty());
        assert!(
            batch
                .diagnostics()
                .iter()
                .any(|d| d.code == "ambiguous_values")
        );
        assert_eq!(batch.source(), &source()?);
        assert_eq!(batch.plan_fingerprint(), plan.fingerprint());
        Ok(())
    }

    #[test]
    fn extraction_refusal_preserves_the_original_error_source() -> Result {
        let p = plans()?;
        let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
        let doc = RawDocument::parse(PID)?;
        let limits = StorageLimits {
            extraction: ecspect_core::observables::extract::ExtractionLimits {
                visits: 0,
                ..Default::default()
            },
            ..Default::default()
        };
        let error = plan
            .prepare(&source()?, &doc, limits)
            .err()
            .ok_or("budget ignored")?;
        assert!(matches!(error, PreparationError::Extraction(_)));
        assert!(error.source().is_some_and(|e| {
            e.downcast_ref::<ecspect_core::observables::extract::ExtractionError>()
                .is_some()
        }));
        Ok(())
    }

    #[test]
    fn empty_selection_has_the_same_identity_as_the_explicit_complete_recipe_set() -> Result {
        let p = plans()?;
        let all = PreparationPlan::new(&p.dataset, &p.registry, "raw", &[])?;
        let explicit = PreparationPlan::new(
            &p.dataset,
            &p.registry,
            "raw",
            &["answer", "data", "name", "pid"],
        )?;
        assert_eq!(all.fingerprint(), explicit.fingerprint());
        let doc = RawDocument::parse(PID)?;
        let batch = all.prepare(&source()?, &doc, StorageLimits::default())?;
        assert_eq!(batch.records().len(), 1);
        assert_eq!(batch.limits().total_bytes, 8 * 1024 * 1024);
        Ok(())
    }
}
