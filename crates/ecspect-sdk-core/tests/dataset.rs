use ecspect_sdk_core::{
    Error,
    catalogue::Catalogue,
    dataset::{DatasetPlan, DeclarationFreshness},
};
#[path = "dataset/batch.rs"]
mod batch;
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
const RELEASE: &str = r#"{format_version=2,version="V20261111",stage="candidate",predecessor="V20261031.1",ecs={version="9.5.0",sha256="bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4"},ocsf={version="1.9.0",sha256="b124383abb10ae01eaceae29e3ef19b94a032283506302c5360397192bc011ed"},alignment="in_progress",notes={summary="fixture",scope=["selected structure"],changes=["native plans"],compatibility={status="unassessed",detail="no semantic claim"},migration=[],exceptions=[{scope="OCSF",disposition="pending",reason="not qualified",impact="no equivalence claim"}]}}"#;
const CONFIG: &str = r#"{format_version=1,dataset="test.auth",catalogue_version="V20261111",ecs_version="9.5.0",roles_populated=["actor"],stale_after="2027-01-31",selections=[{kind="event",id="login",class="authentication",activity="logon",profiles=[{domain="identity",name="actor"}]},{kind="event",id="logout",class="authentication",activity="logoff",profiles=[]},{kind="state",id="inventory",name="host"},{kind="record",id="raw",name="raw"}]}"#;
impl Fixture {
    fn new() -> Result<Self, Error> {
        let run = env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("test run required".into()))?;
        let root = PathBuf::from(run).join(format!(
            "dataset-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("catalogue"))?;
        fs::create_dir_all(root.join("reference/ecs"))?;
        fs::create_dir(root.join("correspondences"))?;
        let core = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ecspect-core");
        fs::copy(
            core.join("reference/ecs/9.5.0.ncl"),
            root.join("reference/ecs/9.5.0.ncl"),
        )?;
        fs::copy(
            core.join("reference/compatibility-policy.ncl"),
            root.join("reference/compatibility-policy.ncl"),
        )?;
        fs::write(
            root.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[{id="release",kind="release",module="release.ncl"},{id="datasets/test",kind="dataset_config",module="config.ncl"},{id="events/auth",kind="event",module="event.ncl"},{id="profiles/actor",kind="profile",module="profile.ncl"},{id="states/host",kind="state",module="state.ncl"},{id="records/raw",kind="record",module="record.ncl"},{id="events/unselected",kind="event",module="unselected.ncl"}]}"#,
        )?;
        fs::write(root.join("catalogue/release.ncl"), RELEASE)?;
        fs::write(root.join("catalogue/config.ncl"), CONFIG)?;
        fs::write(
            root.join("catalogue/event.ncl"),
            r#"{class="authentication",domain="identity",compatible_event_category=["authentication"],activities=[{name="logon"},{name="logoff"}]}"#,
        )?;
        fs::write(
            root.join("catalogue/profile.ncl"),
            r#"{name="actor",requirements={format_version=2,domain="identity",fields={"user.name"={type="keyword",semantics={role="actor"}}}}}"#,
        )?;
        fs::write(
            root.join("catalogue/state.ncl"),
            r#"{name="host",event_kind="asset",requirements={format_version=2,domain="endpoint"}}"#,
        )?;
        fs::write(
            root.join("catalogue/record.ncl"),
            r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"}}}}"#,
        )?;
        fs::write(
            root.join("catalogue/unselected.ncl"),
            r#"{class="unused",domain="endpoint",schema=std.fail_with "unselected schema must stay lazy"}"#,
        )?;
        Ok(Self(root))
    }
    fn compile(&self) -> Result<DatasetPlan, Error> {
        DatasetPlan::compile(&Catalogue::load(&self.0)?, "release", "datasets/test")
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
const LOGIN: &[u8]=br#"{"event":{"dataset":"test.auth"},"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root"}}"#;
#[test]
fn dataset_roles_accept_pinned_object_roles_without_asserting_observed_presence()
-> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/config.ncl"),
        CONFIG.replace(
            "roles_populated=[\"actor\"]",
            "roles_populated=[\"actor\",\"target\",\"effective\",\"parent\"]",
        ),
    )?;
    let plan = f.compile()?;
    assert_eq!(
        plan.config().roles_populated,
        ["actor", "target", "effective", "parent"]
    );
    assert!(plan.validate_raw("login", LOGIN)?.structure_valid());
    Ok(())
}

#[test]
fn dataset_roles_refuse_semantic_subject_and_duplicate_declarations() -> Result<(), Error> {
    let f = Fixture::new()?;
    for roles in [r#"["subject"]"#, r#"["actor","actor"]"#] {
        fs::write(
            f.0.join("catalogue/config.ncl"),
            CONFIG.replace(
                "roles_populated=[\"actor\"]",
                &format!("roles_populated={roles}"),
            ),
        )?;
        let err = f
            .compile()
            .err()
            .ok_or_else(|| Error::Invalid(format!("invalid roles accepted: {roles}")))?;
        assert!(
            err.to_string().contains("roles must be known and unique"),
            "{err}"
        );
        assert!(err.to_string().contains("datasets/test"), "{err}");
    }
    Ok(())
}

#[test]
fn dataset_profile_references_use_all_named_classes_with_domain_checks() -> Result<(), Error> {
    let f = Fixture::new()?;
    let profile = f.0.join("catalogue/profile.ncl");
    fs::write(
        &profile,
        fs::read_to_string(&profile)?.replacen('{', "{classes=[\"authentication\",\"unused\"],", 1),
    )?;
    fs::write(
        f.0.join("catalogue/unselected.ncl"),
        r#"{class="unused",domain="endpoint"}"#,
    )?;
    let err = f
        .compile()
        .err()
        .ok_or_else(|| Error::Invalid("wrong-domain profile reference accepted".into()))?;
    assert!(
        err.to_string().contains("different profile domain"),
        "{err}"
    );
    fs::write(
        f.0.join("catalogue/unselected.ncl"),
        r#"{class="unused",domain="identity"}"#,
    )?;
    let before = f.compile()?;
    assert!(before.validate_raw("login", LOGIN)?.structure_valid());
    fs::write(
        f.0.join("catalogue/unselected.ncl"),
        r#"{class="unused",domain="identity",deprecated=true}"#,
    )?;
    let after = f.compile()?;
    assert_ne!(before.source_fingerprint(), after.source_fingerprint());
    assert!(after.validate_raw("login", LOGIN)?.structure_valid());
    Ok(())
}

#[test]
fn dataset_resolves_names_and_conjoins_dataset_with_each_selected_plan() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = f.compile()?;
    assert_eq!(
        plan.selection_ids().collect::<Vec<_>>(),
        ["inventory", "login", "logout", "raw"]
    );
    assert_eq!(plan.release().version(), "V20261111");
    assert_eq!(plan.config().roles_populated, ["actor"]);
    assert_eq!(plan.source_fingerprint().len(), 64);
    fs::remove_dir_all(f.0.join("catalogue"))?;
    assert!(plan.validate_raw("login", LOGIN)?.structure_valid());
    assert!(!plan.validate_raw("logout", LOGIN)?.structure_valid());
    assert!(plan.validate_raw("logout",br#"{"event":{"dataset":"test.auth"},"ecspect":{"class":"authentication","activity":"logoff"}}"#)?.structure_valid());
    assert!(
        plan.validate_raw(
            "inventory",
            br#"{"event":{"dataset":"test.auth","kind":"asset"}}"#
        )?
        .structure_valid()
    );
    assert!(
        plan.validate_raw(
            "raw",
            br#"{"event":{"dataset":"test.auth","action":"vendor.unknown"}}"#
        )?
        .structure_valid()
    );
    for raw in [
        br#"{"event":{"dataset":"elsewhere","action":"x"}}"#.as_slice(),
        br#"{"event":{"action":"x"}}"#,
        br#"{"event":{"dataset":["test.auth"],"action":"x"}}"#,
        br#"{"event.dataset":"test.auth","event":{"action":"x"}}"#,
    ] {
        let report = plan.validate_raw("raw", raw)?;
        assert!(!report.structure_valid());
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.source.id == "datasets/test" && d.diagnostic.path == "/event/dataset")
        );
    }
    assert!(plan.validate_raw("missing", LOGIN).is_err());
    assert!(
        plan.validate_raw("login", br#"{"event":{"dataset":"a","dataset":"b"}}"#)
            .is_err()
    );
    Ok(())
}
#[test]
fn declaration_freshness_is_explicit_inclusive_and_not_observed_log_freshness() -> Result<(), Error>
{
    let f = Fixture::new()?;
    let plan = f.compile()?;
    assert_eq!(
        plan.declaration_freshness_on("2027-01-31")?,
        DeclarationFreshness::Current
    );
    assert_eq!(
        plan.declaration_freshness_on("2027-02-01")?,
        DeclarationFreshness::Stale
    );
    assert!(plan.declaration_freshness_on("2027-02-30").is_err());
    fs::write(
        f.0.join("catalogue/config.ncl"),
        CONFIG.replace(",stale_after=\"2027-01-31\"", ""),
    )?;
    let next = f.compile()?;
    assert_eq!(
        next.declaration_freshness_on("2027-02-01")?,
        DeclarationFreshness::NotDeclared
    );
    assert_ne!(plan.source_fingerprint(), next.source_fingerprint());
    Ok(())
}
#[test]
fn invalid_configurations_and_version_mismatches_fail_before_event_admission() -> Result<(), Error>
{
    let f = Fixture::new()?;
    for source in [
        CONFIG.replace("V20261111", "V20261112"),
        CONFIG.replace("9.5.0", "9.4.0"),
        CONFIG.replace("test.auth", "test.*"),
        CONFIG.replace("2027-01-31", "2027-02-30"),
        CONFIG.replace("id=\"logout\"", "id=\"login\""),
        CONFIG.replace("activity=\"logoff\"", "activity=\"logon\""),
        CONFIG.replace(
            "roles_populated=[\"actor\"]",
            "roles_populated=[\"invented\"]",
        ),
        CONFIG.replace("name=\"actor\"", "name=\"missing\""),
    ] {
        fs::write(f.0.join("catalogue/config.ncl"), &source)?;
        assert!(f.compile().is_err(), "{source}");
    }
    Ok(())
}
#[test]
fn release_pins_notes_and_versions_are_validated_without_certifying_alignment() -> Result<(), Error>
{
    let f = Fixture::new()?;
    for source in [
        RELEASE.replace(
            "bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4",
            &"0".repeat(64),
        ),
        RELEASE.replace(
            "b124383abb10ae01eaceae29e3ef19b94a032283506302c5360397192bc011ed",
            &"0".repeat(64),
        ),
        RELEASE.replace("V20261111", "V20260230"),
        RELEASE.replace("V20261031.1", "V20261111"),
        RELEASE.replace("stage=\"candidate\"", "stage=\"invented\""),
        RELEASE.replace("alignment=\"in_progress\"", "alignment=\"aligned\""),
        RELEASE.replace("summary=\"fixture\"", "summary=\"\""),
        RELEASE.replacen('{', "{unknown=true,", 1),
    ] {
        fs::write(f.0.join("catalogue/release.ncl"), &source)?;
        assert!(f.compile().is_err(), "{source}");
    }
    Ok(())
}
#[test]
fn ambiguous_names_are_refused_and_content_changes_change_source_fingerprint() -> Result<(), Error>
{
    let f = Fixture::new()?;
    let before = f.compile()?;
    fs::write(
        f.0.join("catalogue/unselected.ncl"),
        r#"{class="authentication",domain="identity",schema=std.fail_with "do not expand ambiguity"}"#,
    )?;
    let err = f
        .compile()
        .err()
        .ok_or_else(|| Error::Invalid("ambiguous class accepted".into()))?;
    assert!(err.to_string().contains("ambiguous"), "{err}");
    fs::write(
        f.0.join("catalogue/unselected.ncl"),
        r#"{class="unused",domain="endpoint"}"#,
    )?;
    fs::write(
        f.0.join("catalogue/profile.ncl"),
        r#"{name="actor",requirements={format_version=2,domain="identity",fields={"user.id"={type="keyword"}}}}"#,
    )?;
    let after = f.compile()?;
    assert_ne!(before.source_fingerprint(), after.source_fingerprint());
    assert!(before.validate_raw("login", LOGIN)?.structure_valid());
    assert!(!after.validate_raw("login", LOGIN)?.structure_valid());
    Ok(())
}

#[test]
fn naming_projection_rejects_oversized_unselected_metadata() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/unselected.ncl"),
        format!("{{class=\"{}\",domain=\"endpoint\"}}", "a".repeat(513)),
    )?;
    assert!(
        f.compile().is_err(),
        "unbounded name retained in resolution index"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn dataset_cannot_switch_repository_via_a_catalogue_symlink() -> Result<(), Error> {
    let real = Fixture::new()?;
    let alias = Fixture(real.0.with_extension("alias"));
    fs::create_dir(&alias.0)?;
    std::os::unix::fs::symlink(real.0.join("catalogue"), alias.0.join("catalogue"))?;
    let catalogue = Catalogue::load(&alias.0)?;
    assert!(
        DatasetPlan::compile(&catalogue, "release", "datasets/test").is_err(),
        "repository root silently switched through catalogue link"
    );
    Ok(())
}

#[test]
fn resolution_errors_keep_configuration_selection_and_candidate_ids() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/config.ncl"),
        CONFIG.replace("name=\"actor\"", "name=\"missing\""),
    )?;
    let error = f
        .compile()
        .err()
        .ok_or_else(|| Error::Invalid("missing profile accepted".into()))?;
    let message = error.to_string();
    assert!(
        ["datasets/test", "login", "missing"]
            .iter()
            .all(|id| message.contains(id)),
        "{message}"
    );
    fs::write(f.0.join("catalogue/config.ncl"), CONFIG)?;
    fs::write(
        f.0.join("catalogue/unselected.ncl"),
        r#"{class="authentication",domain="identity"}"#,
    )?;
    let error = f
        .compile()
        .err()
        .ok_or_else(|| Error::Invalid("ambiguous name accepted".into()))?;
    let message = error.to_string();
    assert!(
        ["datasets/test", "login", "events/auth", "events/unselected"]
            .iter()
            .all(|id| message.contains(id)),
        "{message}"
    );
    Ok(())
}

#[test]
fn compilation_observation_preserves_admission_and_source_identity() -> Result<(), Error> {
    use ecspect_sdk_core::compilation::CompilationPhase;
    let f = Fixture::new()?;
    let catalogue = Catalogue::load(&f.0)?;
    let mut progress = Vec::new();
    let observed =
        DatasetPlan::compile_with_observer(&catalogue, "release", "datasets/test", &mut |phase| {
            progress.push(phase)
        })?;
    assert_eq!(
        progress
            .iter()
            .map(|p| (p.phase, p.items))
            .collect::<Vec<_>>(),
        [
            (CompilationPhase::Inputs, 2),
            (CompilationPhase::Names, 5),
            (CompilationPhase::Objects, 0),
            (CompilationPhase::Selections, 4),
            (CompilationPhase::SourceCheck, 4),
        ]
    );
    let plain = f.compile()?;
    assert_eq!(observed.source_fingerprint(), plain.source_fingerprint());
    assert!(observed.validate_raw("login", LOGIN)?.structure_valid());
    assert!(!observed.validate_raw("logout", LOGIN)?.structure_valid());
    fs::write(
        f.0.join("catalogue/config.ncl"),
        CONFIG.replace("V20261111", "V20261112"),
    )?;
    progress.clear();
    assert!(
        DatasetPlan::compile_with_observer(&catalogue, "release", "datasets/test", &mut |phase| {
            progress.push(phase)
        },)
        .is_err()
    );
    assert!(
        progress.is_empty(),
        "failed input check must not report completion"
    );
    Ok(())
}

#[test]
fn maintained_source_changes_during_compilation_refuse_even_with_preserved_mtime()
-> Result<(), Error> {
    use ecspect_sdk_core::compilation::CompilationPhase;
    let f = Fixture::new()?;
    let catalogue = Catalogue::load(&f.0)?;
    let path = f.0.join("catalogue/unselected.ncl");
    let source = fs::read_to_string(&path)?;
    let modified = fs::metadata(&path)?.modified()?;
    let mut phases = Vec::new();
    let mut mutation = Ok(());
    let result =
        DatasetPlan::compile_with_observer(&catalogue, "release", "datasets/test", &mut |p| {
            phases.push(p.phase);
            if p.phase == CompilationPhase::Selections {
                mutation = (|| -> Result<(), Error> {
                    fs::write(&path, format!("{source}\n# changed during compilation\n"))?;
                    fs::OpenOptions::new()
                        .write(true)
                        .open(&path)?
                        .set_times(fs::FileTimes::new().set_modified(modified))?;
                    Ok(())
                })();
            }
        });
    mutation?;
    assert_eq!(fs::metadata(path)?.modified()?, modified);
    let error = result
        .err()
        .ok_or_else(|| Error::Invalid("changed maintained sources accepted".into()))?;
    assert!(
        error
            .to_string()
            .contains("maintained sources changed during dataset compilation"),
        "{error}"
    );
    assert_eq!(phases.last(), Some(&CompilationPhase::Selections));
    assert!(!phases.contains(&CompilationPhase::SourceCheck));
    Ok(())
}
