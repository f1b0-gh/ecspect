use super::*;
use serde_json::json;
use std::{
    env, fs,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self, Error> {
        let run = env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| invalid("reuse test", "owned test run required"))?;
        let root = PathBuf::from(run).join(format!(
            "selection-reuse-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("catalogue"))?;
        let fixture = Self(root);
        fixture.write(
            "manifest",
            r#"{format_version=1,ecs_version="9.5.0",entries=[
            {id="events/auth",kind="event",module="auth.ncl"},
            {id="events/session",kind="event",module="session.ncl"},
            {id="events/process",kind="event",module="process.ncl"},
            {id="objects/extra",kind="extension_object",module="extra.ncl"},
            {id="profiles/common",kind="profile",module="common.ncl"},
            {id="profiles/network",kind="profile",module="network.ncl"},
            {id="profiles/auth_only",kind="profile",module="auth_only.ncl"}]}"#,
        )?;
        fixture.write("auth", r#"{class="authentication",domain="identity",compatible_event_category=["authentication"],activities=[{name="logon"},{name="logoff"}],schema={format_version=1,fields={"user.name"={required=true,cardinality="scalar"}}}}"#)?;
        fixture.write("session", r#"{class="session",domain="identity",compatible_event_category=["session"],activities=[{name="end"}]}"#)?;
        fixture.write("process", r#"{class="process",domain="endpoint",compatible_event_category=["process"],activities=[{name="start"}]}"#)?;
        fixture.write("extra", r#"{name="extra",instantiated_as="extra",roles=["target"],state_graph=false,fields=[{path="event.ecspect.extra.reuse_marker",type="keyword"}]}"#)?;
        fixture.write("common", r#"{name="common",classes=["authentication","session"],requirements={format_version=2,domain="identity",fields={"user.id"={type="keyword"}}}}"#)?;
        fixture.write("network", r#"{name="network",requirements={format_version=2,domain="identity"},schema={format_version=1,fields={"source.ip"={required=true,cardinality="scalar"}}}}"#)?;
        fixture.write("auth_only", r#"{name="auth_only",classes=["authentication"],requirements={format_version=2,domain="identity"}}"#)?;
        Ok(fixture)
    }
    fn write(&self, name: &str, source: &str) -> Result<(), Error> {
        fs::write(self.0.join("catalogue").join(format!("{name}.ncl")), source)?;
        Ok(())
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
fn selected(id: &str, activity: &str, profiles: &[&str]) -> Selection {
    Selection::Event {
        definition: format!("events/{id}"),
        activity: activity.into(),
        profiles: profiles.iter().map(|p| format!("profiles/{p}")).collect(),
    }
}
const GOOD: &[u8] = br#"{"ecspect":{"class":"authentication","activity":"logon"},"event":{"category":["authentication"]},"user":{"name":"root","id":"42"},"source":{"ip":"192.0.2.1"}}"#;

#[test]
fn batch_reuse_shares_immutable_event_and_profile_allocations() -> Result<(), Error> {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<ValidationPlan>();
    let f = Fixture::new()?;
    let plans = ValidationPlan::compile_many(
        &f.catalogue()?,
        &[
            selected("auth", "logon", &["common"]),
            selected("auth", "logoff", &["common"]),
        ],
    )?;
    assert!(plans[0].validate_raw(GOOD)?.structure_valid());
    assert!(!plans[1].validate_raw(GOOD)?.structure_valid());
    let (Check::Event { plan: a, .. }, Check::Event { plan: b, .. }) =
        (&plans[0].components[0].check, &plans[1].components[0].check)
    else {
        return Err(invalid("reuse test", "event components missing"));
    };
    assert!(
        std::ptr::eq(&**a, &**b),
        "repeated activities retain duplicate event plans"
    );
    let (Check::Profile(a), Check::Profile(b)) =
        (&plans[0].components[1].check, &plans[1].components[1].check)
    else {
        return Err(invalid("reuse test", "profile components missing"));
    };
    assert!(
        std::ptr::eq(&**a, &**b),
        "repeated profiles retain duplicate overlays"
    );
    assert!(Arc::ptr_eq(&plans[0].ecs, &plans[1].ecs));
    assert!(Arc::ptr_eq(
        &plans[0].sources[plans[0].ecs_source],
        &plans[1].sources[plans[1].ecs_source]
    ));
    assert!(Arc::ptr_eq(&plans[0].sources[0], &plans[1].sources[0]));
    assert!(Arc::ptr_eq(&plans[0].sources[2], &plans[1].sources[2]));
    Ok(())
}

#[test]
fn batch_reuse_preserves_full_reports_and_interleaved_source_positions() -> Result<(), Error> {
    let f = Fixture::new()?;
    let catalogue = f.catalogue()?;
    let selections = [
        selected("auth", "logon", &["common", "network"]),
        selected("auth", "logoff", &["network", "common"]),
        selected("session", "end", &["common"]),
    ];
    let together = ValidationPlan::compile_many(&catalogue, &selections)?;
    for (plan, expected) in together.iter().zip([
        vec![
            "events/auth",
            "objects/extra",
            "profiles/common",
            "events/session",
            "profiles/network",
            "embedded:ecspect-core/ecs/9.5.0",
        ],
        vec![
            "events/auth",
            "objects/extra",
            "profiles/network",
            "profiles/common",
            "events/session",
            "embedded:ecspect-core/ecs/9.5.0",
        ],
        vec![
            "events/session",
            "objects/extra",
            "profiles/common",
            "events/auth",
            "embedded:ecspect-core/ecs/9.5.0",
        ],
    ]) {
        assert_eq!(
            plan.sources().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            expected
        );
    }
    let probes = [
        GOOD.to_vec(),
        br#"{"ecspect":{"class":"session","activity":"end"},"user":{"id":"42"}}"#.to_vec(),
        br#"{"ecspect":{"class":"authentication","activity":"logoff"},"user":{"name":42},"source":{"ip":null}}"#.to_vec(),
        b"{}".to_vec(),
    ];
    for (selection, plan) in selections.iter().zip(&together) {
        let separate = ValidationPlan::compile(&catalogue, selection)?;
        assert_eq!(
            json!(plan.sources().collect::<Vec<_>>()),
            json!(separate.sources().collect::<Vec<_>>())
        );
        for raw in &probes {
            assert_eq!(
                serde_json::to_value(plan.validate_raw(raw)?)?,
                serde_json::to_value(separate.validate_raw(raw)?)?
            );
        }
    }
    assert!(together[0].validate_raw(GOOD)?.structure_valid());
    assert!(together[2].validate_raw(&probes[1])?.structure_valid());
    assert!(!together[1].validate_raw(GOOD)?.structure_valid());
    Ok(())
}

#[test]
fn batch_reuse_still_refuses_a_later_inapplicable_profile() -> Result<(), Error> {
    let f = Fixture::new()?;
    for (first, later, expected) in [
        (
            selected("auth", "logon", &["auth_only"]),
            selected("session", "end", &["auth_only"]),
            "profile excludes selected class",
        ),
        (
            selected("auth", "logon", &["common"]),
            selected("process", "start", &["common"]),
            "incompatible domain",
        ),
        (
            selected("auth", "logon", &["common"]),
            selected("auth", "absent", &["common"]),
            "unknown selected activity",
        ),
    ] {
        let error = ValidationPlan::compile_many(&f.catalogue()?, &[first, later])
            .err()
            .ok_or_else(|| invalid("reuse test", "inapplicable selection accepted"))?;
        assert!(error.to_string().contains(expected), "{error}");
    }
    Ok(())
}

#[test]
fn batch_reuse_is_not_retained_across_independent_preparations() -> Result<(), Error> {
    let f = Fixture::new()?;
    let catalogue = f.catalogue()?;
    let selection = selected("auth", "logon", &["common"]);
    let before = ValidationPlan::compile(&catalogue, &selection)?;
    let path = f.0.join("catalogue/common.ncl");
    fs::write(
        &path,
        fs::read_to_string(&path)?.replace("user.id", "user.email"),
    )?;
    let after = ValidationPlan::compile(&catalogue, &selection)?;
    assert!(before.validate_raw(GOOD)?.structure_valid());
    assert!(!after.validate_raw(GOOD)?.structure_valid());
    assert_ne!(
        json!(before.sources().collect::<Vec<_>>()),
        json!(after.sources().collect::<Vec<_>>())
    );
    Ok(())
}

#[test]
fn batch_reuse_reloads_event_activities_on_a_new_call() -> Result<(), Error> {
    let f = Fixture::new()?;
    let catalogue = f.catalogue()?;
    let selection = selected("auth", "logoff", &[]);
    let before = ValidationPlan::compile(&catalogue, &selection)?;
    let path = f.0.join("catalogue/auth.ncl");
    fs::write(
        &path,
        fs::read_to_string(&path)?.replace(",{name=\"logoff\"}", ""),
    )?;
    let error = ValidationPlan::compile(&catalogue, &selection)
        .err()
        .ok_or_else(|| invalid("reuse test", "removed activity accepted"))?;
    assert!(
        error.to_string().contains("unknown selected activity"),
        "{error}"
    );
    assert!(before.validate_raw(br#"{"ecspect":{"class":"authentication","activity":"logoff"},"user":{"name":"root"}}"#)?.structure_valid());
    Ok(())
}

#[test]
fn batch_reuse_preserves_cold_unknown_activity_error_precedence() -> Result<(), Error> {
    let f = Fixture::new()?;
    let path = f.0.join("catalogue/auth.ncl");
    fs::write(
        &path,
        fs::read_to_string(&path)?.replace("domain=\"identity\"", "domain=\"invalid domain\""),
    )?;
    let error = ValidationPlan::compile(&f.catalogue()?, &selected("auth", "absent", &[]))
        .err()
        .ok_or_else(|| invalid("reuse test", "unknown activity accepted"))?;
    assert!(
        error.to_string().contains("unknown selected activity"),
        "{error}"
    );
    Ok(())
}

#[test]
fn native_owner_selection_combines_event_and_profile_without_confusing_array_layouts()
-> Result<(), Error> {
    let f = Fixture::new()?;
    f.write("auth",r#"{class="authentication",domain="identity",compatible_event_category=["authentication"],activities=[{name="logon"}],schema={format_version=1,fields={process={cardinality="array",fields={parent={cardinality="array",fields={pid={cardinality="scalar"}}}}}}}}"#)?;
    let catalogue = f.catalogue()?;
    let plan = ValidationPlan::compile(&catalogue, &selected("auth", "logon", &["network"]))?;
    let selector = plan.object_selector("process.parent")?;
    let doc = RawDocument::parse(br#"{"process":[{"parent":[{"pid":42}]}]}"#)?;
    assert_eq!(
        selector.select(&doc)?.occurrences[0].pointer,
        "/process/0/parent/0"
    );
    assert!(
        plan.object_selector("user").is_err(),
        "open extra fields are not native owner coverage"
    );
    f.write("network",r#"{name="network",requirements={format_version=2,domain="identity"},schema={format_version=1,fields={process={cardinality="scalar",fields={parent={cardinality="array",fields={pid={cardinality="scalar"}}}}}}}}"#)?;
    let conflicting =
        ValidationPlan::compile(&f.catalogue()?, &selected("auth", "logon", &["network"]))?;
    assert!(conflicting.object_selector("process.parent").is_err());
    Ok(())
}

#[test]
fn sequential_preparation_preserves_reports_and_reuses_only_immutable_plans() -> Result<(), Error> {
    let f = Fixture::new()?;
    let catalogue = f.catalogue()?;
    let selections = [
        selected("auth", "logon", &["common", "network"]),
        selected("auth", "logoff", &["network", "common"]),
        selected("session", "end", &["common"]),
    ];
    let mut preparation = SelectionPreparation::new(&catalogue, &mut |_| Ok(()), None, None)?;
    let mut sequential = Vec::new();
    for selection in &selections {
        sequential.extend(preparation.compile(
            std::slice::from_ref(selection),
            &mut |_| Ok(()),
            None,
        )?);
    }
    assert!(Arc::ptr_eq(
        &sequential[0].sources[0],
        &sequential[1].sources[0]
    ));
    assert!(Arc::ptr_eq(
        &sequential[0].sources[2],
        &sequential[1].sources[3]
    ));
    assert!(sequential[0].validate_raw(GOOD)?.structure_valid());
    assert!(!sequential[1].validate_raw(GOOD)?.structure_valid());
    let session = br#"{"ecspect":{"class":"session","activity":"end"},"user":{"id":"42"}}"#;
    assert!(sequential[2].validate_raw(session)?.structure_valid());
    for (selection, plan) in selections.iter().zip(&sequential) {
        let separate = ValidationPlan::compile(&catalogue, selection)?;
        assert_eq!(
            json!(plan.sources().collect::<Vec<_>>()),
            json!(separate.sources().collect::<Vec<_>>())
        );
        assert_eq!(
            json!(
                plan.requirements()
                    .map(|(source, r)| (source, r.format_version, &r.domain, &r.fields, &r.any_of))
                    .collect::<Vec<_>>()
            ),
            json!(
                separate
                    .requirements()
                    .map(|(source, r)| (source, r.format_version, &r.domain, &r.fields, &r.any_of))
                    .collect::<Vec<_>>()
            )
        );
        for raw in [GOOD, session.as_slice(), b"{}"] {
            assert_eq!(
                json!(plan.validate_raw(raw)?),
                json!(separate.validate_raw(raw)?)
            );
        }
    }
    let error = preparation
        .compile(
            &[selected("process", "start", &["common"])],
            &mut |_| Ok(()),
            None,
        )
        .err()
        .ok_or_else(|| invalid("reuse test", "cross-domain profile accepted"))?;
    assert!(error.to_string().contains("incompatible domain"), "{error}");
    Ok(())
}

#[test]
fn sequential_preparation_bounds_retained_routes_and_reloads_after_renewal() -> Result<(), Error> {
    let f = Fixture::new()?;
    let catalogue = f.catalogue()?;
    let selection = selected("auth", "logon", &["common"]);
    let mut preparation = SelectionPreparation::new(&catalogue, &mut |_| Ok(()), None, None)?;
    let first = preparation.compile(std::slice::from_ref(&selection), &mut |_| Ok(()), None)?;
    assert!(preparation.compile(&[], &mut |_| Ok(()), None).is_err());
    let rest = preparation.compile(&vec![selection.clone(); 63], &mut |_| Ok(()), None)?;
    assert_eq!(rest.len(), 63);
    assert!(Arc::ptr_eq(&first[0].sources[0], &rest[62].sources[0]));
    assert!(
        preparation
            .compile(std::slice::from_ref(&selection), &mut |_| Ok(()), None)
            .is_err()
    );
    drop(preparation);
    let path = f.0.join("catalogue/common.ncl");
    fs::write(
        &path,
        fs::read_to_string(&path)?.replace("user.id", "user.email"),
    )?;
    let mut renewed = SelectionPreparation::new(&catalogue, &mut |_| Ok(()), None, None)?;
    let after = renewed.compile(&[selection], &mut |_| Ok(()), None)?;
    assert!(first[0].validate_raw(GOOD)?.structure_valid());
    assert!(!after[0].validate_raw(GOOD)?.structure_valid());
    assert_ne!(
        json!(first[0].sources().collect::<Vec<_>>()),
        json!(after[0].sources().collect::<Vec<_>>())
    );
    Ok(())
}

#[test]
fn sequential_preparation_keeps_global_object_admission() -> Result<(), Error> {
    let f = Fixture::new()?;
    f.write("extra", r#"{name="extra",instantiated_as="extra",roles=["target"],state_graph=false,fields=[{path="event.ecspect.extra.reuse_marker",type="not_a_type"}]}"#)?;
    let catalogue = f.catalogue()?;
    let error = SelectionPreparation::new(&catalogue, &mut |_| Ok(()), None, None)
        .err()
        .ok_or_else(|| invalid("reuse test", "unused invalid object accepted"))?;
    assert!(error.to_string().contains("not_a_type"), "{error}");
    assert!(ValidationPlan::compile(&catalogue, &selected("auth", "logon", &[])).is_err());
    Ok(())
}

#[test]
fn sequential_preparation_obeys_content_guard_and_cannot_resume_after_refusal() -> Result<(), Error>
{
    let f = Fixture::new()?;
    fs::create_dir(f.0.join("reference"))?;
    fs::create_dir(f.0.join("correspondences"))?;
    let catalogue = f.catalogue()?;
    let epoch = crate::snapshot::capture(&f.0)?;
    let mut guard = |_| {
        if crate::snapshot::capture(&f.0)? != epoch {
            return Err(invalid("reuse test", "source content changed"));
        }
        Ok(())
    };
    let mut preparation = SelectionPreparation::new(&catalogue, &mut guard, None, None)?;
    let selection = selected("auth", "logon", &["common"]);
    let first = preparation.compile(std::slice::from_ref(&selection), &mut guard, None)?;
    assert!(first[0].validate_raw(GOOD)?.structure_valid());
    let path = f.0.join("catalogue/common.ncl");
    let modified = path.metadata()?.modified()?;
    fs::write(
        &path,
        fs::read_to_string(&path)?.replace("user.id", "user.email"),
    )?;
    fs::File::options()
        .write(true)
        .open(&path)?
        .set_times(fs::FileTimes::new().set_modified(modified))?;
    assert_eq!(path.metadata()?.modified()?, modified);
    let error = preparation
        .compile(std::slice::from_ref(&selection), &mut guard, None)
        .err()
        .ok_or_else(|| invalid("reuse test", "changed content accepted"))?;
    assert!(
        error.to_string().contains("source content changed"),
        "{error}"
    );
    assert!(
        preparation
            .compile(std::slice::from_ref(&selection), &mut |_| Ok(()), None)
            .is_err(),
        "failed preparation was reused"
    );
    let mut independent = SelectionPreparation::new(&catalogue, &mut |_| Ok(()), None, None)?;
    let after = independent.compile(&[selection], &mut |_| Ok(()), None)?;
    assert!(!after[0].validate_raw(GOOD)?.structure_valid());
    Ok(())
}

#[test]
fn sequential_preparation_refuses_to_resume_a_partial_selection_failure() -> Result<(), Error> {
    let f = Fixture::new()?;
    let catalogue = f.catalogue()?;
    let mut preparation = SelectionPreparation::new(&catalogue, &mut |_| Ok(()), None, None)?;
    let good = selected("auth", "logon", &["common"]);
    let bad = selected("auth", "absent", &["common"]);
    assert!(
        preparation
            .compile(&[good.clone(), bad], &mut |_| Ok(()), None)
            .is_err()
    );
    assert!(
        preparation.compile(&[good], &mut |_| Ok(()), None).is_err(),
        "failed preparation was reused"
    );
    Ok(())
}

#[test]
fn sequential_preparation_preserves_dataset_limits_and_error_context() -> Result<(), Error> {
    let f = Fixture::new()?;
    let catalogue = f.catalogue()?;
    let selection = selected("auth", "logon", &["common"]);
    let mut preparation = SelectionPreparation::new(&catalogue, &mut |_| Ok(()), None, None)?;
    let contexts = vec![("dataset/a", "logon"); 65];
    let plans = preparation.compile(
        &vec![selection.clone(); 65],
        &mut |_| Ok(()),
        Some(&contexts),
    )?;
    assert_eq!(plans.len(), 65);
    assert!(plans[64].validate_raw(GOOD)?.structure_valid());
    assert!(
        preparation
            .compile(&[selection], &mut |_| Ok(()), Some(&[]))
            .is_err()
    );
    let error = preparation
        .compile(
            &[selected("auth", "absent", &[])],
            &mut |_| Ok(()),
            Some(&[("dataset/b", "bad")]),
        )
        .err()
        .ok_or_else(|| invalid("reuse test", "bad dataset selection accepted"))?;
    match error {
        Error::Selection {
            configuration,
            selection,
            source,
        } => {
            assert_eq!(configuration, "dataset/b");
            assert_eq!(selection, "bad");
            assert!(source.to_string().contains("unknown selected activity"));
        }
        other => return Err(other),
    }
    Ok(())
}

#[test]
fn native_record_link_lookup_intersects_compiled_event_and_profile() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    fixture.write(
        "extra",
        r#"{name="fixture_link",instantiated_as="fixture_link",roles=["target"],fields=[
        {path="ecspect.target.fixture_link.from",type="keyword"},
        {path="ecspect.target.fixture_link.to",type="keyword"}]}"#,
    )?;
    let schema = r#"{format_version=1,fields={
        process={cardinality="array",fields={name={cardinality="scalar"}},variant={field="name",cases={source={},foreign={}}}},
        rule={cardinality="array",fields={id={cardinality="scalar"}}},
        "ecspect.target.fixture_link"={cardinality="array",fields={from={required=true,cardinality="scalar"},to={required=true,cardinality="scalar"}}}
    },record_links={"ecspect.target.fixture_link"={from={root="process",unique=true},to="rule"}}}"#;
    fixture.write("auth", &format!(r#"{{class="authentication",domain="identity",compatible_event_category=["authentication"],activities=[{{name="logon"}}],schema={schema}}}"#))?;
    let narrowed = schema.replace(
        "root=\"process\",unique=true",
        "root=\"process\",unique=true,variant=\"source\"",
    );
    fixture.write("common", &format!(r#"{{name="common",classes=["authentication"],requirements={{format_version=2,domain="identity"}},schema={narrowed}}}"#))?;
    let plans = ValidationPlan::compile_many(
        &fixture.catalogue()?,
        &[
            selected("auth", "logon", &[]),
            selected("auth", "logon", &["common"]),
        ],
    )?;
    let doc = RawDocument::parse(
        br#"{"process":[{"name":"source"},{"name":"foreign"}],"rule":[{"id":"r"}]}"#,
    )?;
    assert!(
        plans[0]
            .record_link_index("ecspect.target.fixture_link", "from", "to", &doc)?
            .resolve("/process/1")?
            .is_none()
    );
    let index = plans[1].record_link_index("ecspect.target.fixture_link", "from", "to", &doc)?;
    assert!(index.resolve("/process/0")?.is_none());
    assert!(index.resolve("/process/1").is_err());
    let bad = RawDocument::parse(br#"{"process":[{"name":"source"},{"name":"foreign"}],"rule":[{"id":"r"}],"ecspect":{"target":{"fixture_link":[{"from":"/process/1","to":"/rule/0"}]}}}"#)?;
    assert!(
        plans[0]
            .record_link_index("ecspect.target.fixture_link", "from", "to", &bad)?
            .resolve("/process/1")?
            .is_some()
    );
    assert!(
        plans[1]
            .record_link_index("ecspect.target.fixture_link", "from", "to", &bad)
            .is_err()
    );
    Ok(())
}
