use ecspect_sdk_core::{
    Error,
    catalogue::Catalogue,
    validation::{Selection, ValidationPlan},
};
use std::{
    collections::BTreeSet,
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self, Error> {
        let run = env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("test run required".into()))?;
        let root = PathBuf::from(run).join(format!(
            "selected-sdk-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("catalogue"))?;
        fs::write(
            root.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[
          {id="events/auth",kind="event",module="auth.ncl"},
          {id="profiles/actor",kind="profile",module="actor.ncl"},
          {id="states/host",kind="state",module="host.ncl"},
          {id="records/raw",kind="record",module="raw.ncl"}]}"#,
        )?;
        fs::write(
            root.join("catalogue/auth.ncl"),
            r#"{class="authentication",domain="identity",compatible_event_category=["authentication"],activities=[{name="logon"},{name="logoff"}],schema={format_version=1,fields={"user.name"={required=true,cardinality="scalar"}}}}"#,
        )?;
        fs::write(
            root.join("catalogue/actor.ncl"),
            r#"{name="actor",classes=["authentication"],requirements={format_version=2,domain="identity",fields={"user.id"={type="keyword",semantics={role="actor",stable=true}}}},schema={format_version=1,fields={"source.ip"={required=true,cardinality="scalar"}}}}"#,
        )?;
        fs::write(
            root.join("catalogue/host.ncl"),
            r#"{name="host",event_kind="asset",requirements={format_version=2,domain="endpoint",fields={"host.id"={type="keyword"}}},schema={format_version=1,fields={"host.name"={required=true,cardinality="scalar"}}}}"#,
        )?;
        fs::write(
            root.join("catalogue/raw.ncl"),
            r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"}}}}"#,
        )?;
        Ok(Self(root))
    }
    fn catalogue(&self) -> Result<Catalogue, Error> {
        Catalogue::load(&self.0)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn event() -> Selection {
    Selection::Event {
        definition: "events/auth".into(),
        activity: "logon".into(),
        profiles: vec!["profiles/actor".into()],
    }
}
const GOOD: &[u8] = br#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root","id":"42"},"source":{"ip":"192.0.2.1"}}"#;

fn check_sources(plan: &ValidationPlan, definitions: &[&str]) -> Result<(), Error> {
    const ECS: &str = "embedded:ecspect-core/ecs/9.5.0";
    let mut expected: BTreeSet<_> = definitions.iter().copied().collect();
    assert!(expected.insert(ECS));
    let observed: BTreeSet<_> = plan.sources().map(|source| source.id.as_str()).collect();
    assert_eq!(observed, expected);
    assert_eq!(plan.sources().len(), expected.len(), "duplicate provenance");
    let embedded = plan
        .sources()
        .find(|source| source.id == ECS)
        .ok_or_else(|| Error::Invalid("embedded ECS provenance missing".into()))?;
    let authority = embedded
        .embedded_authority
        .as_ref()
        .ok_or_else(|| Error::Invalid("embedded ECS authority missing".into()))?;
    assert_eq!(authority.package, "ecspect-core");
    assert_eq!(authority.reference_version, "9.5.0");
    assert_eq!(
        authority.source_sha256,
        ecspect_sdk_core::ecs::EcsReference::load()?.source_sha256()
    );
    assert_eq!(embedded.module, PathBuf::from("reference/ecs/9.5.0.ncl"));
    assert_eq!(embedded.evaluated_sha256.len(), 64);
    assert!(
        plan.sources()
            .filter(|source| source.id != ECS)
            .all(|source| source.embedded_authority.is_none())
    );
    Ok(())
}

fn add_class(f: &Fixture, id: &str, source: &str) -> Result<(), Error> {
    let manifest = f.0.join("catalogue/manifest.ncl");
    let text = fs::read_to_string(&manifest)?;
    fs::write(
        manifest,
        text.replace(
            "]}",
            &format!(",{{id=\"events/{id}\",kind=\"event\",module=\"{id}.ncl\"}}]}}"),
        ),
    )?;
    fs::write(f.0.join(format!("catalogue/{id}.ncl")), source)?;
    Ok(())
}

#[test]
fn profile_class_references_refuse_missing_wrong_domain_and_ambiguous_names() -> Result<(), Error> {
    let f = Fixture::new()?;
    let profile = f.0.join("catalogue/actor.ncl");
    fs::write(
        &profile,
        fs::read_to_string(&profile)?.replace(
            "classes=[\"authentication\"]",
            "classes=[\"authentication\",\"account_change\"]",
        ),
    )?;
    let error = ValidationPlan::compile(&f.catalogue()?, &event())
        .err()
        .ok_or_else(|| Error::Invalid("missing referenced class accepted".into()))?;
    assert!(error.to_string().contains("profiles/actor"), "{error}");
    assert!(error.to_string().contains("account_change"), "{error}");
    add_class(&f, "other", r#"{class="account_change",domain="endpoint"}"#)?;
    let error = ValidationPlan::compile(&f.catalogue()?, &event())
        .err()
        .ok_or_else(|| Error::Invalid("wrong-domain referenced class accepted".into()))?;
    assert!(error.to_string().contains("domain"), "{error}");
    fs::write(
        f.0.join("catalogue/other.ncl"),
        r#"{class="account_change",domain="identity"}"#,
    )?;
    add_class(
        &f,
        "duplicate",
        r#"{class="account_change",domain="identity"}"#,
    )?;
    let error = ValidationPlan::compile(&f.catalogue()?, &event())
        .err()
        .ok_or_else(|| Error::Invalid("ambiguous referenced class accepted".into()))?;
    assert!(error.to_string().contains("ambiguous"), "{error}");
    assert!(error.to_string().contains("events/other"), "{error}");
    assert!(error.to_string().contains("events/duplicate"), "{error}");
    fs::write(
        f.0.join("catalogue/duplicate.ncl"),
        r#"{class="account_change",domain="endpoint"}"#,
    )?;
    let error = ValidationPlan::compile(&f.catalogue()?, &event())
        .err()
        .ok_or_else(|| Error::Invalid("cross-domain duplicate class accepted".into()))?;
    assert!(error.to_string().contains("ambiguous"), "{error}");
    Ok(())
}

#[test]
fn profile_class_references_retain_provenance_without_conjoining_other_event_schemas()
-> Result<(), Error> {
    let f = Fixture::new()?;
    let profile = f.0.join("catalogue/actor.ncl");
    fs::write(
        &profile,
        fs::read_to_string(&profile)?.replace(
            "classes=[\"authentication\"]",
            "classes=[\"authentication\",\"account_change\"]",
        ),
    )?;
    let other = r#"{class="account_change",domain="identity",schema={format_version=1,fields={"user.email"={required=true}}}}"#;
    add_class(&f, "other", other)?;
    add_class(
        &f,
        "unrelated",
        r#"{class="unrelated",domain="identity",schema=std.fail_with "unrelated schema must remain lazy"}"#,
    )?;
    let plans = ValidationPlan::compile_many(&f.catalogue()?, &[event(), event()])?;
    for plan in &plans {
        assert!(plan.validate_raw(GOOD)?.structure_valid());
        assert_eq!(plan.sources().filter(|s| s.id == "events/other").count(), 1);
    }
    let before = plans[0]
        .sources()
        .find(|s| s.id == "events/other")
        .ok_or_else(|| Error::Invalid("referenced class provenance missing".into()))?
        .evaluated_sha256
        .clone();
    fs::write(
        f.0.join("catalogue/other.ncl"),
        other.replace("user.email", "user.full_name"),
    )?;
    let next = ValidationPlan::compile(&f.catalogue()?, &event())?;
    assert!(
        next.sources()
            .any(|s| s.id == "events/other" && s.evaluated_sha256 != before)
    );
    fs::remove_dir_all(f.0.join("catalogue"))?;
    assert!(next.validate_raw(GOOD)?.structure_valid());
    Ok(())
}

#[test]
fn shared_class_references_keep_profile_diagnostic_indices_and_unique_provenance()
-> Result<(), Error> {
    let f = Fixture::new()?;
    add_class(&f, "other", r#"{class="account_change",domain="identity"}"#)?;
    let profile = f.0.join("catalogue/actor.ncl");
    let text = fs::read_to_string(&profile)?.replace(
        "classes=[\"authentication\"]",
        "classes=[\"authentication\",\"account_change\"]",
    );
    fs::write(&profile, &text)?;
    let manifest = f.0.join("catalogue/manifest.ncl");
    fs::write(
        &manifest,
        fs::read_to_string(&manifest)?.replace(
            "]}",
            ",{id=\"profiles/second\",kind=\"profile\",module=\"second.ncl\"}]}",
        ),
    )?;
    fs::write(
        f.0.join("catalogue/second.ncl"),
        text.replace("name=\"actor\"", "name=\"second\"")
            .replace("user.id", "user.email"),
    )?;
    let selection = Selection::Event {
        definition: "events/auth".into(),
        activity: "logon".into(),
        profiles: vec!["profiles/actor".into(), "profiles/second".into()],
    };
    let plan = ValidationPlan::compile(&f.catalogue()?, &selection)?;
    assert_eq!(plan.sources().filter(|s| s.id == "events/other").count(), 1);
    check_sources(
        &plan,
        &[
            "events/auth",
            "events/other",
            "profiles/actor",
            "profiles/second",
        ],
    )?;
    let report = plan.validate_raw(GOOD)?;
    assert_eq!(report.diagnostics.len(), 1);
    assert_eq!(report.diagnostics[0].source.id, "profiles/second");
    Ok(())
}

#[test]
fn sdk_plan_conjoins_selected_activity_and_profile_without_runtime_source_access()
-> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = ValidationPlan::compile(&f.catalogue()?, &event())?;
    check_sources(&plan, &["events/auth", "profiles/actor"])?;
    assert!(plan.sources().all(|s| s.evaluated_sha256.len() == 64));
    assert_eq!(plan.requirements().count(), 1);
    assert!(plan.requirements().next().is_some_and(|(_, r)| {
        r.fields["user.id"]
            .semantics
            .as_ref()
            .is_some_and(|s| s.stable)
    }));
    fs::remove_dir_all(f.0.join("catalogue"))?;
    for _ in 0..3 {
        assert!(plan.validate_raw(GOOD)?.structure_valid());
    }
    for (raw, source) in [
        (
            r#"{"ecspect":{"class":"authentication","activity":"logoff"},"user":{"name":"root","id":"42"},"source":{"ip":"192.0.2.1"}}"#,
            "events/auth",
        ),
        (
            r#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root"},"source":{"ip":"192.0.2.1"}}"#,
            "profiles/actor",
        ),
        (
            r#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"id":"42"},"source":{"ip":"192.0.2.1"}}"#,
            "events/auth",
        ),
        (
            r#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root","id":"42"},"source":{"ip":"invalid"}}"#,
            "profiles/actor",
        ),
    ] {
        let report = plan.validate_raw(raw.as_bytes())?;
        assert!(!report.structure_valid(), "{raw}");
        assert!(report.diagnostics.iter().any(|d| d.source.id == source));
    }
    assert!(
        plan.validate_raw(br#"{"user":{"id":"a","id":"b"}}"#)
            .is_err()
    );
    assert!(plan.validate_raw(b"invalid").is_err());
    Ok(())
}

#[test]
fn states_and_records_preserve_unclassified_actions_and_check_requirements() -> Result<(), Error> {
    let f = Fixture::new()?;
    let c = f.catalogue()?;
    let state = ValidationPlan::compile(
        &c,
        &Selection::State {
            definition: "states/host".into(),
        },
    )?;
    assert!(state.validate_raw(br#"{"event":{"kind":"asset","action":"inventory"},"host":{"id":"h1","name":"host"}}"#)?.structure_valid());
    for raw in [
        r#"{"event":{"kind":"event"},"host":{"id":"h1","name":"host"}}"#,
        r#"{"event":{"kind":["asset"]},"host":{"id":"h1","name":"host"}}"#,
        r#"{"event":{"kind":"asset"},"host":{"id":"h1"}}"#,
        r#"{"event":{"kind":"asset"},"host":{"name":"host"}}"#,
        r#"{"event":{"kind":"asset"},"host":{"id":"h1","name":"host"},"ecspect":{"class":"authentication"}}"#,
        r#"{"event":{"kind":"asset"},"host":{"id":"h1","name":"host"},"ecspect.activity.hidden":null}"#,
    ] {
        assert!(
            !state.validate_raw(raw.as_bytes())?.structure_valid(),
            "{raw}"
        );
    }
    let record = ValidationPlan::compile(
        &c,
        &Selection::Record {
            definition: "records/raw".into(),
        },
    )?;
    assert!(
        record
            .validate_raw(br#"{"event":{"action":"vendor.unknown"}}"#)?
            .structure_valid()
    );
    assert!(
        !record
            .validate_raw(
                br#"{"event":{"action":"vendor.unknown"},"ecspect":{"class":"authentication"}}"#
            )?
            .structure_valid()
    );
    Ok(())
}

#[test]
fn compilation_refuses_unknown_wrong_kind_duplicate_or_incompatible_selections() -> Result<(), Error>
{
    let f = Fixture::new()?;
    let c = f.catalogue()?;
    for selection in [
        Selection::Event {
            definition: "events/auth".into(),
            activity: "missing".into(),
            profiles: vec![],
        },
        Selection::Event {
            definition: "events/auth".into(),
            activity: "logon".into(),
            profiles: vec!["profiles/actor".into(), "profiles/actor".into()],
        },
        Selection::Event {
            definition: "events/auth".into(),
            activity: "logon".into(),
            profiles: vec!["states/host".into()],
        },
        Selection::State {
            definition: "events/auth".into(),
        },
        Selection::Record {
            definition: "missing".into(),
        },
    ] {
        assert!(ValidationPlan::compile(&c, &selection).is_err());
    }
    for source in [
        r#"{name="actor",requirements={format_version=2,domain="endpoint"}}"#,
        r#"{name="actor",classes=["network"],requirements={format_version=2,domain="identity"}}"#,
        r#"{name="actor",classes=[],requirements={format_version=2,domain="identity"}}"#,
        r#"{name="actor",classes=["authentication","authentication"],requirements={format_version=2,domain="identity"}}"#,
    ] {
        fs::write(f.0.join("catalogue/actor.ncl"), source)?;
        assert!(ValidationPlan::compile(&c, &event()).is_err(), "{source}");
    }
    Ok(())
}

#[test]
fn state_kind_cannot_be_redeclared_or_silently_ignored() -> Result<(), Error> {
    let f = Fixture::new()?;
    let c = f.catalogue()?;
    let selection = Selection::State {
        definition: "states/host".into(),
    };
    for source in [
        r#"{name="host",event_kind="alert",requirements={format_version=2,domain="endpoint"}}"#,
        r#"{name="host",event_kind="asset",requirements={format_version=2,domain="endpoint",fields={"event.kind"={type="keyword"}}}}"#,
        r#"{name="host",event_kind="asset",requirements={format_version=2,domain="endpoint"},schema={format_version=1,fields={event={fields={kind={}}}}}}"#,
        r#"{name="host",event_kind="asset",requirements={format_version=2,domain="endpoint"},schema={format_version=1,fields={"event.action"={}},value_variants=[{field="event.action",cases={x={fields={"event.kind"={}}}}}]}}"#,
    ] {
        fs::write(f.0.join("catalogue/host.ncl"), source)?;
        assert!(ValidationPlan::compile(&c, &selection).is_err(), "{source}");
    }
    Ok(())
}

#[test]
fn selected_plan_keeps_exact_numbers_and_evaluated_source_identity() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"process.pid"={required=true,cardinality="scalar",maximum=9007199254740993}}}}"#,
    )?;
    let catalogue = f.catalogue()?;
    let selection = Selection::Record {
        definition: "records/raw".into(),
    };
    let first = ValidationPlan::compile(&catalogue, &selection)?;
    assert!(
        first
            .validate_raw(br#"{"process":{"pid":9007199254740993}}"#)?
            .structure_valid()
    );
    assert!(
        !first
            .validate_raw(br#"{"process":{"pid":9007199254740994}}"#)?
            .structure_valid()
    );
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"process.pid"={required=true,cardinality="scalar",maximum=9007199254740994}}}}"#,
    )?;
    let second = ValidationPlan::compile(&catalogue, &selection)?;
    assert_ne!(
        first
            .sources()
            .next()
            .ok_or_else(|| Error::Invalid("missing provenance".into()))?
            .evaluated_sha256,
        second
            .sources()
            .next()
            .ok_or_else(|| Error::Invalid("missing provenance".into()))?
            .evaluated_sha256
    );
    assert!(
        second
            .validate_raw(br#"{"process":{"pid":9007199254740994}}"#)?
            .structure_valid()
    );
    assert!(
        !first
            .validate_raw(br#"{"process":{"pid":9007199254740994}}"#)?
            .structure_valid()
    );
    Ok(())
}

#[test]
fn state_refuses_an_array_ancestor_but_accepts_sibling_constraints() -> Result<(), Error> {
    let f = Fixture::new()?;
    let catalogue = f.catalogue()?;
    let selection = Selection::State {
        definition: "states/host".into(),
    };
    fs::write(
        f.0.join("catalogue/host.ncl"),
        r#"{name="host",event_kind="asset",requirements={format_version=2,domain="endpoint"},schema={format_version=1,fields={event={cardinality="array"}}}}"#,
    )?;
    assert!(
        ValidationPlan::compile(&catalogue, &selection).is_err(),
        "array event cannot hold the scalar state kind"
    );
    fs::write(
        f.0.join("catalogue/host.ncl"),
        r#"{name="host",event_kind="asset",requirements={format_version=2,domain="endpoint"},schema={format_version=1,fields={event={cardinality="scalar",fields={action={required=true}}}}}}"#,
    )?;
    let plan = ValidationPlan::compile(&catalogue, &selection)?;
    assert!(
        plan.validate_raw(br#"{"event":{"kind":"asset","action":"inventory"}}"#)?
            .structure_valid()
    );
    assert!(
        !plan
            .validate_raw(br#"{"event":{"kind":"asset"}}"#)?
            .structure_valid()
    );
    Ok(())
}
