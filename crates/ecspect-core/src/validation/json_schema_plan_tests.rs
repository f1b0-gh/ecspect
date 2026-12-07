use super::*;
use crate::{
    catalogue::Catalogue,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};
fn compiler() -> Result<&'static SchemaCompiler, Error> {
    static C: OnceLock<Result<SchemaCompiler, Error>> = OnceLock::new();
    C.get_or_init(|| SchemaCompiler::new(BTreeMap::new()))
        .as_ref()
        .map_err(|e| Error::Invalid(e.to_string()))
}
fn witness(
    name: &str,
    schema: String,
    cases: &[(&str, bool)],
    validate: impl Fn(&str) -> Result<bool, Error>,
) -> Result<Value, Error> {
    let parsed: Value = serde_json::from_str(&schema)?;
    assert_eq!(
        parsed["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    for (input, expected) in cases {
        assert_eq!(validate(input)?, *expected, "{name}: {input}");
    }
    if let Some(root) = std::env::var_os("ECSPECT_SCHEMA_FIXTURES") {
        let root = PathBuf::from(root);
        std::fs::create_dir_all(&root)?;
        let cases: Vec<_> = cases
            .iter()
            .map(|(input, expected)| json!({"input":input,"native":expected,"schema":expected}))
            .collect();
        std::fs::write(
            root.join(format!("{name}.json")),
            format!(
                "{{\"schema\":{schema},\"cases\":{}}}\n",
                serde_json::to_string(&cases)?
            ),
        )?;
    }
    Ok(parsed)
}
#[test]
fn event_exports_class_activities_categories_and_native_fields() -> Result<(), Error> {
    let plan=compiler()?.compile_event(serde_json::from_value(json!({"class":"authentication","domain":"identity","compatible_event_category":["authentication"],"activities":[{"name":"logon"},{"name":"logoff"}],"schema":{"format_version":1,"fields":{"user.name":{"required":true,"cardinality":"scalar"}}}}))?)?;
    witness(
        "event_plan",
        plan.export_json_schema()?,
        &[
            (
                r#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root"}}"#,
                true,
            ),
            (
                r#"{"ecspect":{"class":"authentication","activity":"logoff"},"user":{"name":"root"},"event":{"category":["authentication","network"]}}"#,
                true,
            ),
            (
                r#"{"ecspect":{"class":"authentication","activity":"connect"},"user":{"name":"root"}}"#,
                false,
            ),
            (
                r#"{"ecspect":{"class":"network","activity":"logon"},"user":{"name":"root"}}"#,
                false,
            ),
            (
                r#"{"ecspect":{"class":"authentication","activity":"logon"}}"#,
                false,
            ),
            (
                r#"{"ecspect.class":"authentication","ecspect.activity":"logon","user":{"name":"root"}}"#,
                false,
            ),
            (
                r#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root"},"event":{"category":[]}}"#,
                false,
            ),
            (
                r#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root"},"event":{"category":["network"]}}"#,
                false,
            ),
        ],
        |text| Ok(plan.validate_raw(text.as_bytes())?.is_empty()),
    )?;
    Ok(())
}
#[test]
fn requirements_export_respects_versioned_nonempty_array_routes() -> Result<(), Error> {
    for version in [1, 2] {
        let plan=compiler()?.compile_requirements(serde_json::from_value(json!({"format_version":version,"domain":"network","fields":{"dns.answers.data":{"type":"keyword"},"event.category":{"type":"keyword","allowed_values":["network"]}}}))?)?;
        witness(
            &format!("requirements_v{version}"),
            plan.export_json_schema()?,
            &[
                (
                    r#"{"dns":{"answers":[{"data":"a"},{"data":"b"}]},"event":{"category":["network"]}}"#,
                    version == 2,
                ),
                (
                    r#"{"dns":{"answers":{"data":"a"}},"event":{"category":["network"]}}"#,
                    version == 1,
                ),
                (
                    r#"{"dns":{"answers":[]},"event":{"category":["network"]}}"#,
                    false,
                ),
                (
                    r#"{"dns":{"answers":[{"data":"a"},{}]},"event":{"category":["network"]}}"#,
                    false,
                ),
                (
                    r#"{"dns":{"answers":[{"data":""}]},"event":{"category":["network"]}}"#,
                    false,
                ),
                (
                    r#"{"dns":{"answers":{"data":"a"}},"event":{"category":"network"}}"#,
                    false,
                ),
                (
                    r#"{"dns":{"answers":{"data":"a"}},"event":{"category":[]}}"#,
                    false,
                ),
            ],
            |text| Ok(plan.validate_structure_raw(text.as_bytes())?.is_empty()),
        )?;
    }
    Ok(())
}
#[test]
fn requirement_alternatives_preserve_unproven_semantic_needs() -> Result<(), Error> {
    let plan=compiler()?.compile_requirements(serde_json::from_value(json!({"format_version":2,"domain":"identity","fields":{"event.action":{"type":"keyword","semantics":{"nature":"request"}}},"any_of":[{"user.name":{"type":"keyword"}},{"user.id":{"type":"keyword"}}]}))?)?;
    let exported = witness(
        "requirements_semantics",
        plan.export_json_schema()?,
        &[
            (
                r#"{"event":{"action":"login"},"user":{"name":"root"}}"#,
                true,
            ),
            (r#"{"event":{"action":["login"]},"user":{"id":"u"}}"#, true),
            (
                r#"{"event":{"action":"login"},"user":{"name":null,"id":"u"}}"#,
                true,
            ),
            (r#"{"event":{"action":""},"user":{"id":"u"}}"#, false),
            (r#"{"event":{"action":[]},"user":{"id":"u"}}"#, false),
            (r#"{"event":{"action":"login"}}"#, false),
            (r#"{"event":{"action":"login"},"user":{"id":[]}}"#, false),
        ],
        |text| Ok(plan.validate_structure_raw(text.as_bytes())?.is_empty()),
    )?;
    assert_eq!(exported["x-ecspect-semantic-status"], "not_evaluated");
    assert_eq!(
        exported["x-ecspect-requirements"]["fields"]["event.action"]["semantics"]["nature"],
        "request"
    );
    Ok(())
}
#[test]
fn record_export_rejects_classification_keys_without_regex_end_ambiguity() -> Result<(), Error> {
    let plan=compiler()?.compile_record(serde_json::from_value(json!({"record":"raw_action","schema":{"format_version":1,"fields":{"event.action":{"required":true,"cardinality":"scalar"}}}}))?)?;
    witness(
        "record_plan",
        plan.export_json_schema()?,
        &[
            (r#"{"event":{"action":"connect"}}"#, true),
            (
                r#"{"event":{"action":"connect"},"ecspect":{"class":null}}"#,
                false,
            ),
            (
                r#"{"event":{"action":"connect"},"ecspect":{"activity.hidden":"x"}}"#,
                false,
            ),
            (
                r#"{"event":{"action":"connect"},"ecspect.class":"x"}"#,
                false,
            ),
            (
                r#"{"event":{"action":"connect"},"ecspect.class.hidden":"x"}"#,
                false,
            ),
            (r#"{"event":{"action":"connect"},"ecspect":null}"#, false),
            (
                r#"{"event":{"action":"connect"},"ecspect":{"classification":"x"}}"#,
                true,
            ),
            (
                r#"{"event":{"action":"connect"},"ecspect.class\n":null}"#,
                true,
            ),
            (
                r#"{"event":{"action":"connect"},"ecspect":{"activity\n":null}}"#,
                true,
            ),
            (r#"{"message":"only"}"#, false),
        ],
        |text| Ok(plan.validate_raw(text.as_bytes())?.is_empty()),
    )?;
    Ok(())
}
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self, Error> {
        static N: AtomicUsize = AtomicUsize::new(0);
        let base = std::env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| invalid("fixture", "owned run required"))?;
        let root = PathBuf::from(base).join(format!(
            "plan-export-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&root)?;
        std::fs::create_dir(root.join("catalogue"))?;
        let f = Self(root);
        f.write("manifest",r#"{format_version=1,ecs_version="9.5.0",entries=[{id="events/auth",kind="event",module="auth.ncl"},{id="profiles/common",kind="profile",module="common.ncl"},{id="states/account",kind="state",module="account.ncl"},{id="records/raw",kind="record",module="raw.ncl"},{id="objects/extra",kind="extension_object",module="extra.ncl"}]}"#)?;
        f.write("auth",r#"{class="authentication",domain="identity",compatible_event_category=["authentication"],activities=[{name="logon"},{name="logoff"}],schema=import "auth_fields.ncl"}"#)?;
        f.write("auth_fields",r#"{format_version=1,fields={"user.name"={required=true,cardinality="scalar",min_length=2}}}"#)?;
        f.write("common",r#"{name="common",classes=["authentication"],requirements={format_version=2,domain="identity",fields={"user.id"={type="keyword",semantics={role="actor",stable=true}}}},schema={format_version=1,fields={"user.id"={cardinality="scalar",min_length=2}}}}"#)?;
        f.write("extra",r#"{name="extra",instantiated_as="extra",roles=["target"],fields=[{path="event.ecspect.extra.marker",type="keyword"}]}"#)?;
        f.write("account",r#"{name="account",event_kind="state",requirements={format_version=2,domain="identity",fields={"user.id"={type="keyword"}}}}"#)?;
        f.write("raw",r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"}}}}"#)?;
        Ok(f)
    }
    fn write(&self, name: &str, text: &str) -> Result<(), Error> {
        std::fs::write(self.0.join("catalogue").join(format!("{name}.ncl")), text)?;
        Ok(())
    }
    fn plan(&self, selection: Selection) -> Result<ValidationPlan, Error> {
        ValidationPlan::compile(&Catalogue::load(&self.0)?, &selection)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn event_selection() -> Selection {
    Selection::Event {
        definition: "events/auth".into(),
        activity: "logon".into(),
        profiles: vec!["profiles/common".into()],
    }
}
#[test]
fn selected_event_binds_exact_activity_profiles_and_definition_sources() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = f.plan(event_selection())?;
    let exported = witness(
        "selected_event",
        plan.export_json_schema()?,
        &[
            (
                r#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root","id":"42"}}"#,
                true,
            ),
            (
                r#"{"ecspect":{"class":"authentication","activity":"logoff"},"user":{"name":"root","id":"42"}}"#,
                false,
            ),
            (
                r#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root","id":"4"}}"#,
                false,
            ),
            (
                r#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"r","id":"42"}}"#,
                false,
            ),
            (
                r#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root"}}"#,
                false,
            ),
            (
                r#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root","id":["42"]}}"#,
                false,
            ),
            ("{}", false),
        ],
        |text| Ok(plan.validate_raw(text.as_bytes())?.structure_valid()),
    )?;
    let sources: Vec<_> = plan.sources().collect();
    assert_eq!(
        exported["x-ecspect-sources"],
        serde_json::to_value(&sources)?
    );
    assert_eq!(exported["allOf"][0]["x-ecspect-source-index"], 0);
    assert_eq!(exported["allOf"][1]["x-ecspect-source-index"], 2);
    assert_eq!(exported["x-ecspect-semantic-status"], "not_evaluated");
    assert_eq!(exported["x-ecspect-native-validation-required"], true);
    Ok(())
}
#[test]
fn selected_states_and_records_preserve_kind_and_classification_prohibitions() -> Result<(), Error>
{
    let f = Fixture::new()?;
    let state = f.plan(Selection::State {
        definition: "states/account".into(),
    })?;
    witness(
        "selected_state",
        state.export_json_schema()?,
        &[
            (r#"{"event":{"kind":"state"},"user":{"id":"u"}}"#, true),
            (r#"{"event":{"kind":"asset"},"user":{"id":"u"}}"#, false),
            (r#"{"event":{"kind":["state"]},"user":{"id":"u"}}"#, false),
            (r#"{"event":{"kind":"state"}}"#, false),
            (
                r#"{"event":{"kind":"state"},"user":{"id":"u"},"ecspect":{"class":"account"}}"#,
                false,
            ),
            (
                r#"{"event":{"kind":"state"},"user":{"id":"u"},"ecspect.activity":null}"#,
                false,
            ),
            (
                r#"{"event":{"kind":"state"},"user":{"id":"u"},"ecspect":{"class\n":null}}"#,
                true,
            ),
        ],
        |text| Ok(state.validate_raw(text.as_bytes())?.structure_valid()),
    )?;
    let record = f.plan(Selection::Record {
        definition: "records/raw".into(),
    })?;
    witness(
        "selected_record",
        record.export_json_schema()?,
        &[
            (r#"{"event":{"action":"unknown"}}"#, true),
            (
                r#"{"event":{"action":"unknown"},"ecspect":{"activity":"x"}}"#,
                false,
            ),
            (
                r#"{"event":{"action":"unknown"},"ecspect.activity.hidden":null}"#,
                false,
            ),
            ("{}", false),
        ],
        |text| Ok(record.validate_raw(text.as_bytes())?.structure_valid()),
    )?;
    Ok(())
}
#[test]
fn selected_export_keeps_compiled_import_hash_and_needs_no_source_io() -> Result<(), Error> {
    let f = Fixture::new()?;
    let original = f.plan(event_selection())?;
    let first = original.export_json_schema()?;
    f.write("auth_fields",r#"{format_version=1,fields={"user.name"={required=true,cardinality="scalar",min_length=8}}}"#)?;
    let changed = f.plan(event_selection())?;
    let a: Value = serde_json::from_str(&first)?;
    let b: Value = serde_json::from_str(&changed.export_json_schema()?)?;
    assert_ne!(
        a["x-ecspect-sources"][0]["evaluated_sha256"],
        b["x-ecspect-sources"][0]["evaluated_sha256"]
    );
    std::fs::remove_dir_all(&f.0)?;
    assert_eq!(original.export_json_schema()?, first);
    Ok(())
}
