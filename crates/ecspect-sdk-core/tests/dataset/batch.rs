use super::*;
use ecspect_sdk_core::{compilation::CompilationPhase, dataset::SourceContracts};

fn add_config(f: &Fixture, name: &str, contents: &str) -> Result<String, Error> {
    let manifest = f.0.join("catalogue/manifest.ncl");
    let text = fs::read_to_string(&manifest)?;
    fs::write(
        &manifest,
        text.replace(
            "]}",
            &format!(
                ",{{id=\"datasets/{name}\",kind=\"dataset_config\",module=\"{name}.ncl\"}}]}}"
            ),
        ),
    )?;
    fs::write(f.0.join(format!("catalogue/{name}.ncl")), contents)?;
    Ok(format!("datasets/{name}"))
}

#[test]
fn batch_shares_preparation_and_preserves_individual_identity_and_admission() -> Result<(), Error> {
    let f = Fixture::new()?;
    let second = add_config(&f, "second", &CONFIG.replace("test.auth", "test.second"))?;
    let catalogue = Catalogue::load(&f.0)?;
    let first = f.compile()?;
    let other = DatasetPlan::compile(&catalogue, "release", &second)?;
    let mut phases = Vec::new();
    let batch = DatasetPlan::compile_many_with_observer(
        &catalogue,
        "release",
        &[&second, "datasets/test"],
        &mut |p| phases.push((p.phase, p.items)),
    )?;
    assert_eq!(
        phases,
        [
            (CompilationPhase::Inputs, 3),
            (CompilationPhase::Names, 5),
            (CompilationPhase::Objects, 0),
            (CompilationPhase::Selections, 8),
            (CompilationPhase::SourceCheck, 8)
        ]
    );
    assert_eq!(batch[0].source_fingerprint(), other.source_fingerprint());
    assert_eq!(batch[1].source_fingerprint(), first.source_fingerprint());
    assert_eq!(
        batch[0].catalogue_fingerprint(),
        batch[1].catalogue_fingerprint()
    );
    assert!(std::ptr::eq(batch[0].release(), batch[1].release()));
    fs::remove_dir_all(f.0.join("catalogue"))?;
    assert!(!batch[0].validate_raw("login", LOGIN)?.structure_valid());
    assert!(batch[1].validate_raw("login", LOGIN)?.structure_valid());
    let raw = String::from_utf8(LOGIN.to_vec())
        .map_err(|e| Error::Invalid(e.to_string()))?
        .replace("test.auth", "test.second");
    assert!(
        batch[0]
            .validate_raw("login", raw.as_bytes())?
            .structure_valid()
    );
    Ok(())
}

#[test]
fn batch_refuses_duplicate_ids_datasets_and_invalid_members_atomically() -> Result<(), Error> {
    let f = Fixture::new()?;
    let second = add_config(&f, "second", CONFIG)?;
    let cat = Catalogue::load(&f.0)?;
    for ids in [vec![], vec!["datasets/test"; 2], vec!["datasets/test"; 65]] {
        let mut phases = Vec::new();
        assert!(
            DatasetPlan::compile_many_with_observer(&cat, "release", &ids, &mut |p| phases
                .push(p.phase))
            .is_err()
        );
        assert!(phases.is_empty());
    }
    let error = DatasetPlan::compile_many(&cat, "release", &["datasets/test", &second])
        .err()
        .ok_or_else(|| Error::Invalid("duplicate dataset accepted".into()))?;
    assert!(error.to_string().contains("duplicate dataset"), "{error}");
    fs::write(
        f.0.join("catalogue/second.ncl"),
        CONFIG
            .replace("test.auth", "test.second")
            .replace("activity=\"logon\"", "activity=\"missing\""),
    )?;
    let mut phases = Vec::new();
    let error = DatasetPlan::compile_many_with_observer(
        &cat,
        "release",
        &["datasets/test", &second],
        &mut |p| phases.push(p.phase),
    )
    .err()
    .ok_or_else(|| Error::Invalid("invalid second dataset accepted".into()))?;
    assert!(error.to_string().contains("datasets/second"), "{error}");
    assert!(error.to_string().contains("login"), "{error}");
    assert!(!phases.contains(&CompilationPhase::Selections));
    assert!(!phases.contains(&CompilationPhase::SourceCheck));
    Ok(())
}

#[test]
fn batch_refuses_source_mutation_after_compiling_all_members() -> Result<(), Error> {
    let f = Fixture::new()?;
    let second = add_config(&f, "second", &CONFIG.replace("test.auth", "test.second"))?;
    let mut changed = Ok(());
    let mut phases = Vec::new();
    let result = DatasetPlan::compile_many_with_observer(
        &Catalogue::load(&f.0)?,
        "release",
        &["datasets/test", &second],
        &mut |p| {
            phases.push(p.phase);
            if p.phase == CompilationPhase::Selections {
                changed = fs::write(
                    f.0.join("catalogue/second.ncl"),
                    format!("# changed\n{}", CONFIG.replace("test.auth", "test.second")),
                );
            }
        },
    );
    changed?;
    let error = result
        .err()
        .ok_or_else(|| Error::Invalid("changed batch source accepted".into()))?;
    assert!(
        error.to_string().contains("maintained sources changed"),
        "{error}"
    );
    assert_eq!(phases.last(), Some(&CompilationPhase::Selections));
    Ok(())
}

#[test]
fn batch_supports_more_than_64_total_selections_with_one_preparation() -> Result<(), Error> {
    let f = Fixture::new()?;
    let mut ids = Vec::new();
    for n in 0..17 {
        ids.push(add_config(
            &f,
            &format!("batch{n}"),
            &CONFIG.replace("test.auth", &format!("test.batch{n}")),
        )?);
    }
    let ids: Vec<_> = ids.iter().map(String::as_str).collect();
    let mut phases = Vec::new();
    let batch = DatasetPlan::compile_many_with_observer(
        &Catalogue::load(&f.0)?,
        "release",
        &ids,
        &mut |p| phases.push((p.phase, p.items)),
    )?;
    assert_eq!(batch.len(), 17);
    assert_eq!(
        phases
            .iter()
            .filter(|(p, _)| *p == CompilationPhase::Objects)
            .count(),
        1
    );
    assert!(phases.contains(&(CompilationPhase::Selections, 68)));
    let selection = ecspect_sdk_core::validation::Selection::Record {
        definition: "records/raw".into(),
    };
    assert!(
        ecspect_sdk_core::validation::ValidationPlan::compile_many(
            &Catalogue::load(&f.0)?,
            &vec![selection; 65]
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn batch_source_contracts_keep_presence_selection_scope_provenance_and_freshness()
-> Result<(), Error> {
    assert!(SourceContracts::new(None)?.declarations().is_none());
    assert!(
        SourceContracts::new(Some(&[]))?
            .declarations()
            .is_some_and(|d| d.is_empty())
    );
    let f = Fixture::new()?;
    let second = add_config(
        &f,
        "second",
        &CONFIG
            .replace("test.auth", "aaa.other")
            .replace(",stale_after=\"2027-01-31\"", ""),
    )?;
    let plans = DatasetPlan::compile_many(
        &Catalogue::load(&f.0)?,
        "release",
        &["datasets/test", &second],
    )?;
    let index = SourceContracts::new(Some(&plans))?;
    assert_eq!(index.declarations().map(<[DatasetPlan]>::len), Some(2));
    let matches: Vec<_> = index.event_sources("authentication", "logon").collect();
    assert_eq!(
        matches
            .iter()
            .map(|s| s.dataset().config().dataset.as_str())
            .collect::<Vec<_>>(),
        ["aaa.other", "test.auth"]
    );
    assert_eq!(
        matches[1].dataset().source_fingerprint(),
        plans[0].source_fingerprint()
    );
    assert_eq!(matches[1].dataset().config_source().id, "datasets/test");
    assert!(
        matches[1]
            .dataset()
            .base_plan(matches[1].selection().id())
            .is_some()
    );
    let ecspect_sdk_core::dataset::DatasetSelection::Event { profiles, .. } =
        matches[1].selection()
    else {
        return Err(Error::Invalid("event contract lost kind".into()));
    };
    assert_eq!(profiles[0].name, "actor");
    let logout = index
        .event_sources("authentication", "logoff")
        .next()
        .ok_or_else(|| Error::Invalid("missing logout".into()))?;
    let ecspect_sdk_core::dataset::DatasetSelection::Event { profiles, .. } = logout.selection()
    else {
        return Err(Error::Invalid("event contract lost kind".into()));
    };
    assert!(profiles.is_empty());
    assert_eq!(index.state_sources("host").count(), 2);
    assert_eq!(index.record_sources("raw").count(), 2);
    assert_eq!(index.event_sources("host", "logon").count(), 0);
    assert_eq!(index.event_sources("authentication", "*").count(), 0);
    let queried = {
        let class = String::from("authentication");
        let activity = String::from("logon");
        index.event_sources(&class, &activity)
    };
    assert_eq!(queried.count(), 2);
    assert_eq!(
        matches[1]
            .dataset()
            .declaration_freshness_on("2027-01-31")?,
        DeclarationFreshness::Current
    );
    assert_eq!(
        matches[1]
            .dataset()
            .declaration_freshness_on("2027-02-01")?,
        DeclarationFreshness::Stale
    );
    assert_eq!(
        matches[0]
            .dataset()
            .declaration_freshness_on("2027-02-01")?,
        DeclarationFreshness::NotDeclared
    );
    fs::remove_dir_all(f.0.join("catalogue"))?;
    assert_eq!(index.event_sources("authentication", "logon").count(), 2);
    Ok(())
}

#[test]
fn batch_source_contracts_refuse_duplicate_datasets_and_mixed_snapshots() -> Result<(), Error> {
    let f = Fixture::new()?;
    let second = add_config(&f, "second", &CONFIG.replace("test.auth", "test.second"))?;
    let duplicates = [f.compile()?, f.compile()?];
    assert!(SourceContracts::new(Some(&duplicates)).is_err());
    let first = f.compile()?;
    fs::write(
        f.0.join("catalogue/unselected.ncl"),
        "{class=\"unused\",domain=\"endpoint\"}",
    )?;
    let second = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", &second)?;
    assert_ne!(
        first.catalogue_fingerprint(),
        second.catalogue_fingerprint()
    );
    assert!(SourceContracts::new(Some(&[first, second])).is_err());
    Ok(())
}

#[test]
fn batch_source_contracts_refuse_distinct_releases_with_the_same_snapshot() -> Result<(), Error> {
    let f = Fixture::new()?;
    let second = add_config(
        &f,
        "second",
        &CONFIG
            .replace("test.auth", "test.second")
            .replace("V20261111", "V20261112"),
    )?;
    let manifest = f.0.join("catalogue/manifest.ncl");
    fs::write(
        &manifest,
        fs::read_to_string(&manifest)?.replace(
            "]}",
            ",{id=\"release_next\",kind=\"release\",module=\"release-next.ncl\"}]}",
        ),
    )?;
    fs::write(
        f.0.join("catalogue/release-next.ncl"),
        RELEASE.replace("V20261111", "V20261112"),
    )?;
    let first = f.compile()?;
    let second = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release_next", &second)?;
    assert_eq!(
        first.catalogue_fingerprint(),
        second.catalogue_fingerprint()
    );
    assert_ne!(
        first.release_source().evaluated_sha256,
        second.release_source().evaluated_sha256
    );
    let error = SourceContracts::new(Some(&[first, second]))
        .err()
        .ok_or_else(|| Error::Invalid("mixed release contracts accepted".into()))?;
    assert!(error.to_string().contains("release"), "{error}");
    Ok(())
}

#[test]
fn batch_review_refuses_change_and_restore_between_progress_callbacks() -> Result<(), Error> {
    let f = Fixture::new()?;
    let path = f.0.join("catalogue/record.ncl");
    let original = fs::read(&path)?;
    let mut write_result = Ok(());
    let result = DatasetPlan::compile_many_with_observer(
        &Catalogue::load(&f.0)?,
        "release",
        &["datasets/test"],
        &mut |p| {
            if p.phase == CompilationPhase::Inputs {
                write_result = fs::write(
                    &path,
                    r#"{record="raw",schema={format_version=1,fields={"event.action"={required=false,cardinality="scalar"}}}}"#,
                );
            } else if p.phase == CompilationPhase::Selections {
                write_result = fs::write(&path, &original);
            }
        },
    );
    write_result?;
    fs::write(&path, original)?;
    let error = result.err().ok_or_else(|| {
        Error::Invalid("transient source admitted under original snapshot".into())
    })?;
    assert!(
        error.to_string().contains("maintained sources changed"),
        "{error}"
    );
    Ok(())
}

#[test]
fn batch_review_refuses_release_aliases_with_identical_evaluated_values() -> Result<(), Error> {
    let f = Fixture::new()?;
    let second = add_config(&f, "second", &CONFIG.replace("test.auth", "test.second"))?;
    let manifest = f.0.join("catalogue/manifest.ncl");
    fs::write(
        &manifest,
        fs::read_to_string(&manifest)?.replace(
            "]}",
            ",{id=\"release_alias\",kind=\"release\",module=\"release-alias.ncl\"}]}",
        ),
    )?;
    fs::write(f.0.join("catalogue/release-alias.ncl"), RELEASE)?;
    let first = f.compile()?;
    let second = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release_alias", &second)?;
    assert_eq!(
        first.release_source().evaluated_sha256,
        second.release_source().evaluated_sha256
    );
    assert_ne!(first.release_source().id, second.release_source().id);
    assert!(SourceContracts::new(Some(&[first, second])).is_err());
    Ok(())
}

#[test]
fn batch_review_early_errors_keep_the_second_selection_of_the_second_config() -> Result<(), Error> {
    let f = Fixture::new()?;
    let second = add_config(
        &f,
        "second",
        &CONFIG
            .replace("test.auth", "test.second")
            .replace("activity=\"logoff\"", "activity=\"invalid.activity\""),
    )?;
    let error = DatasetPlan::compile_many(
        &Catalogue::load(&f.0)?,
        "release",
        &["datasets/test", &second],
    )
    .err()
    .ok_or_else(|| Error::Invalid("invalid selection accepted".into()))?;
    assert!(error.to_string().contains("datasets/second"), "{error}");
    assert!(error.to_string().contains("logout"), "{error}");
    Ok(())
}

#[test]
fn batch_review_common_object_provenance_is_shared_between_plans() -> Result<(), Error> {
    let f = Fixture::new()?;
    let second = add_config(&f, "second", &CONFIG.replace("test.auth", "test.second"))?;
    let manifest = f.0.join("catalogue/manifest.ncl");
    fs::write(
        &manifest,
        fs::read_to_string(&manifest)?.replace(
            "]}",
            ",{id=\"objects/test\",kind=\"extension_object\",module=\"object.ncl\"}]}",
        ),
    )?;
    fs::write(
        f.0.join("catalogue/object.ncl"),
        r#"{name="test",instantiated_as="test",roles=["target"],fields=[{path="dns.ecspect.test.flag",type="boolean"}]}"#,
    )?;
    let plans = DatasetPlan::compile_many(
        &Catalogue::load(&f.0)?,
        "release",
        &["datasets/test", &second],
    )?;
    let mut previous = None;
    for plan in &plans {
        for id in plan.selection_ids() {
            let source = plan
                .base_plan(id)
                .ok_or_else(|| Error::Invalid("missing plan".into()))?
                .sources()
                .find(|s| s.id == "objects/test")
                .ok_or_else(|| Error::Invalid("missing object provenance".into()))?;
            if let Some(previous) = previous {
                assert!(
                    std::ptr::eq(previous, source),
                    "object provenance duplicated per selection"
                );
            }
            previous = Some(source);
        }
    }
    Ok(())
}
