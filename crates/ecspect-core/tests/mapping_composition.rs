use ecspect_core::{
    Error, catalogue::Catalogue, dataset::DatasetPlan, elastic::NativeMapping,
    raw_document::RawDocument,
};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self, Error> {
        let root = PathBuf::from(
            env::var_os("ECSPECT_TEST_RUN")
                .ok_or_else(|| Error::Invalid("test root required".into()))?,
        )
        .join(format!(
            "mapping-composition-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("catalogue"))?;
        fs::create_dir_all(root.join("reference/ecs"))?;
        fs::create_dir(root.join("correspondences"))?;
        let core = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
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
            r#"{format_version=1,ecs_version="9.5.0",entries=[{id="release",kind="release",module="release.ncl"},{id="datasets/test",kind="dataset_config",module="config.ncl"},{id="records/raw",kind="record",module="record.ncl"}]}"#,
        )?;
        // Release identity fixture retained from the existing SDK dataset tests.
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
            r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"},"process.pid"={required=true,cardinality="scalar",minimum=0}}}}"#,
        )?;
        Ok(Self(root))
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn field<'a>(body: &'a Value, path: &str) -> &'a Value {
    let mut value = &body["mappings"];
    for part in path.split('.') {
        value = &value["properties"][part];
    }
    value
}
#[test]
fn requirements_keep_types_alternatives_and_nested_owners() -> Result<(), Error> {
    use ecspect_core::validation::{MappingCardinality, SchemaCompiler};
    let compiler = SchemaCompiler::new(std::collections::BTreeMap::new())?;
    let plan = compiler.compile_requirements(serde_json::from_value(json!({
        "format_version":2,"domain":"network",
        "fields":{"dll.pe.sections.name":{"type":"keyword"},"event.category":{"type":"keyword"}},
        "any_of":[{"source.ip":{"type":"ip"}},{"process.pid":{"type":"long"}}]
    }))?)?;
    let shape = plan.mapping_shape()?;
    assert_eq!(shape.fields()["dll.pe.sections"].kind(), "nested");
    assert_eq!(
        shape.fields()["dll.pe.sections"].cardinality(),
        MappingCardinality::Array
    );
    assert_eq!(
        shape.fields()["event.category"].cardinality(),
        MappingCardinality::Array
    );
    assert_eq!(shape.fields()["process.pid"].kind(), "long");
    assert_eq!(shape.fields()["source.ip"].kind(), "ip");
    assert!(
        !plan
            .validate_structure_raw(br#"{"dll":{"pe":{"sections":[{}]}}}"#)?
            .is_empty()
    );
    Ok(())
}
#[test]
fn event_shape_includes_classification_and_categories_but_record_does_not() -> Result<(), Error> {
    use ecspect_core::validation::SchemaCompiler;
    let compiler = SchemaCompiler::new(std::collections::BTreeMap::new())?;
    let plan=compiler.compile_event(serde_json::from_value(json!({"class":"authentication","domain":"identity",
        "compatible_event_category":["authentication"],"activities":[{"name":"logon"}],
        "schema":{"format_version":1,"fields":{"user.name":{"required":true,"cardinality":"scalar"}}}}))?)?;
    let shape = plan.mapping_shape()?;
    for path in [
        "ecspect.class",
        "ecspect.activity",
        "event.category",
        "user.name",
    ] {
        assert_eq!(shape.fields()[path].kind(), "keyword");
    }
    assert!(
        !plan
            .validate_raw(br#"{"user":{"name":"root"}}"#)?
            .is_empty()
    );
    let record = compiler.compile_record(serde_json::from_value(
        json!({"record":"raw","schema":{"format_version":1,"fields":{"process.pid":{}}}}),
    )?)?;
    let shape = record.mapping_shape()?;
    assert!(shape.fields().contains_key("process.pid"));
    assert!(!shape.fields().contains_key("ecspect.class"));
    Ok(())
}
#[test]
fn dataset_mapping_is_source_bound_and_survives_source_removal() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&fixture.0)?, "release", "datasets/test")?;
    fs::remove_dir_all(fixture.0.join("catalogue"))?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    let body = mapping.index_body();
    assert_eq!(field(body, "event.dataset")["type"], "keyword");
    assert_eq!(field(body, "process.pid")["type"], "long");
    assert_eq!(field(body, "event.action")["type"], "keyword");
    assert!(field(body, "ecspect.class").is_null());
    assert_eq!(
        body["mappings"]["_meta"]["dataset_source_sha256"],
        dataset.source_fingerprint()
    );
    assert_eq!(
        body["mappings"]["_meta"]["catalogue_sha256"],
        dataset.catalogue_fingerprint()
    );
    let base = dataset
        .base_plan("raw")
        .ok_or_else(|| Error::Invalid("missing selection".into()))?;
    let selected = NativeMapping::from_selection(base)?;
    assert!(field(selected.index_body(), "event.dataset").is_null());
    assert_eq!(field(selected.index_body(), "process.pid")["type"], "long");
    assert!(
        dataset
            .validate(
                "raw",
                &RawDocument::parse(
                    br#"{"event":{"dataset":"test.raw","action":"seen"},"process":{"pid":42}}"#
                )?
            )?
            .structure_valid()
    );
    assert!(
        !dataset
            .validate(
                "raw",
                &RawDocument::parse(
                    br#"{"event":{"dataset":"wrong","action":"seen"},"process":{"pid":42}}"#
                )?
            )?
            .structure_valid()
    );
    assert_eq!(NativeMapping::from_dataset(&dataset)?.index_body(), body);
    Ok(())
}
fn composed_fixture() -> Result<Fixture, Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/manifest.ncl"),
        r#"{format_version=1,ecs_version="9.5.0",entries=[
        {id="release",kind="release",module="release.ncl"},{id="datasets/test",kind="dataset_config",module="config.ncl"},
        {id="records/raw",kind="record",module="record.ncl"},{id="events/auth",kind="event",module="event.ncl"},
        {id="profiles/client",kind="profile",module="profile.ncl"},{id="states/host",kind="state",module="state.ncl"}]}"#,
    )?;
    fs::write(
        f.0.join("catalogue/event.ncl"),
        r#"{class="authentication",domain="identity",compatible_event_category=["authentication"],activities=[{name="logon"},{name="logoff"}],schema={format_version=1,fields={"user.name"={required=true,cardinality="scalar"}}}}"#,
    )?;
    fs::write(
        f.0.join("catalogue/profile.ncl"),
        r#"{name="client",classes=["authentication"],requirements={format_version=2,domain="identity",fields={"source.ip"={type="ip"}},any_of=[{"process.pid"={type="long"}},{"user.id"={type="keyword"}}]},schema={format_version=1,fields={"user_agent.original"={cardinality="scalar"}}}}"#,
    )?;
    fs::write(
        f.0.join("catalogue/state.ncl"),
        r#"{name="host",event_kind="state",requirements={format_version=1,domain="identity",fields={"host.name"={type="keyword"}}},schema={format_version=1,fields={"host.id"={cardinality="scalar"}}}}"#,
    )?;
    fs::write(
        f.0.join("catalogue/config.ncl"),
        r#"{format_version=1,dataset="test.raw",catalogue_version="V20261111",ecs_version="9.5.0",roles_populated=[],selections=[{kind="event",id="login",class="authentication",activity="logon",profiles=[{domain="identity",name="client"}]},{kind="event",id="logout",class="authentication",activity="logoff",profiles=[{domain="identity",name="client"}]},{kind="state",id="host",name="host"},{kind="record",id="raw",name="raw"}]}"#,
    )?;
    Ok(f)
}
#[test]
fn composed_dataset_keeps_profiles_states_and_activity_identity() -> Result<(), Error> {
    let f = composed_fixture()?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    let mapping = NativeMapping::from_dataset(&dataset)?;
    for (path, kind) in [
        ("ecspect.class", "keyword"),
        ("ecspect.activity", "keyword"),
        ("event.category", "keyword"),
        ("event.kind", "keyword"),
        ("source.ip", "ip"),
        ("process.pid", "long"),
        ("user.id", "keyword"),
        ("user_agent.original", "keyword"),
        ("host.name", "keyword"),
        ("host.id", "keyword"),
    ] {
        assert_eq!(field(mapping.index_body(), path)["type"], kind, "{path}");
    }
    let selected = |id| -> Result<NativeMapping, Error> {
        NativeMapping::from_selection(
            dataset
                .base_plan(id)
                .ok_or_else(|| Error::Invalid("missing selection".into()))?,
        )
    };
    let login = selected("login")?;
    let logout = selected("logout")?;
    assert_eq!(
        login.index_body()["mappings"]["properties"],
        logout.index_body()["mappings"]["properties"]
    );
    assert_ne!(
        login.index_body()["mappings"]["_meta"]["selection_source_sha256"],
        logout.index_body()["mappings"]["_meta"]["selection_source_sha256"]
    );
    let valid=br#"{"event":{"dataset":"test.raw"},"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root","id":"0"},"source":{"ip":"192.0.2.1"}}"#;
    assert!(dataset.validate_raw("login", valid)?.structure_valid());
    assert!(!dataset.validate_raw("logout", valid)?.structure_valid());
    assert!(
        dataset
            .validate_raw(
                "host",
                br#"{"event":{"dataset":"test.raw","kind":"state"},"host":{"name":"node"}}"#
            )?
            .structure_valid()
    );
    assert!(
        !dataset
            .validate_raw(
                "host",
                br#"{"event":{"dataset":"test.raw","kind":"event"},"host":{"name":"node"}}"#
            )?
            .structure_valid()
    );
    Ok(())
}
#[test]
fn incompatible_record_shapes_refuse_a_shared_dataset_mapping() -> Result<(), Error> {
    let f = Fixture::new()?;
    let path = f.0.join("catalogue/manifest.ncl");
    let text = fs::read_to_string(&path)?;
    fs::write(
        path,
        text.replace(
            "]}",
            ",{id=\"records/other\",kind=\"record\",module=\"other.ncl\"}]}",
        ),
    )?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"entity.target.raw.sample"={raw_type="long",cardinality="scalar"}}}}"#,
    )?;
    fs::write(
        f.0.join("catalogue/other.ncl"),
        r#"{record="other",schema={format_version=1,fields={"entity.target.raw.sample"={raw_type="json",cardinality="scalar"}}}}"#,
    )?;
    let path = f.0.join("catalogue/config.ncl");
    let text = fs::read_to_string(&path)?;
    fs::write(
        path,
        text.replace(
            "name=\"raw\"}]",
            "name=\"raw\"},{kind=\"record\",id=\"other\",name=\"other\"}]",
        ),
    )?;
    let dataset = DatasetPlan::compile(&Catalogue::load(&f.0)?, "release", "datasets/test")?;
    for id in ["raw", "other"] {
        assert!(
            NativeMapping::from_selection(
                dataset
                    .base_plan(id)
                    .ok_or_else(|| Error::Invalid("missing selection".into()))?
            )
            .is_ok()
        );
    }
    assert!(dataset.mapping_shape().is_err());
    assert!(NativeMapping::from_dataset(&dataset).is_err());
    Ok(())
}

#[test]
fn leaf_only_native_schema_requires_explicit_nested_owner() -> Result<(), Error> {
    use ecspect_core::validation::SchemaCompiler;
    let compiler = SchemaCompiler::new(std::collections::BTreeMap::new())?;
    assert!(
        compiler
            .compile(serde_json::from_value(
                json!({"format_version":1,"fields":{"dll.pe.sections.name":{}}})
            )?)
            .is_err()
    );
    let plan = compiler.compile(serde_json::from_value(
        json!({"format_version":1,"fields":{"dll.pe.sections":{"fields":{"name":{}}}}}),
    )?)?;
    let mapping = NativeMapping::from_schema(&plan)?;
    assert_eq!(
        field(mapping.index_body(), "dll.pe.sections")["type"],
        "nested"
    );
    Ok(())
}
