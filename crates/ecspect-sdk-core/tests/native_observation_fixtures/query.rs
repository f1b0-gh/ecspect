use ecspect_core::analytics::observations::ObservationSource;
use ecspect_core::{catalogue::Catalogue, dataset::DatasetPlan, observables::Registry};
use std::{error::Error, fs, path::PathBuf, sync::OnceLock};
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

pub(super) struct Plans {
    pub dataset: DatasetPlan,
    pub registry: Registry,
    pub foreign: Registry,
}
pub(super) fn plans() -> Result<&'static Plans> {
    static PLANS: OnceLock<std::result::Result<Plans, String>> = OnceLock::new();
    PLANS
        .get_or_init(|| compile().map_err(|e| e.to_string()))
        .as_ref()
        .map_err(|e| std::io::Error::other(e.clone()).into())
}

// Adapted from native_analytics_descriptor.rs and observable_registry.rs, with
// the real Nickel compiler, ECS reference and source-bound registry admission.
fn compile() -> Result<Plans> {
    let parent = PathBuf::from(std::env::var_os("ECSPECT_TEST_RUN").ok_or("test root required")?);
    let root = parent.join(format!("observation-query-{}", std::process::id()));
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
      "event.risk_score"={}, "process.pid"={cardinality="scalar",minimum=0}, "process.start"={cardinality="scalar"},
      "dns.answers"={cardinality="array",fields={name={},data={}}}}}}"#,
    )?;
    let definitions = r#"{format_version=1,observables={
      action={value_type="string",fields=[{path="event.action",owner="event"}]},
      risk={required_observables=["action"],associations=[{fields={action="event.action"},context_fields=[{path="event.risk_score",owner="event"}]}]},
      pid={description="original",value_type="integer",role="observed",fields=[{path="process.pid",owner="process"}]},
      name={value_type="string",fields=[{path="dns.answers.name",owner="dns.answers"}]},
      data={value_type="string",fields=[{path="dns.answers.data",owner="dns.answers"}]},
      ip={value_type="ip",fields=[{path="source.ip",owner="source"},{path="destination.ip",owner="destination"}]},
      port={value_type="port",fields=[{path="source.port",owner="source"},{path="destination.port",owner="destination"}]},
      endpoint={required_observables=["ip"],optional_observables=["port"],associations=[
        {fields={ip="source.ip"},optional_fields={port="source.port"},context_fields=[{path="source.domain",owner="source"}]},
        {fields={ip="destination.ip"},optional_fields={port="destination.port"}}]},
      origin={value_type="ip",fields=[{path="event.original",owner="event",selector={kind="header",name="X-Originating-IP",part="ip_literal"}}]},
      timed={required_observables=["pid"],associations=[{fields={pid="process.pid"},context_fields=[{path="process.start",owner="process"}]}]},
      answer={required_observables=["name","data"],linked_fields=[{name="dns.answers.name",data="dns.answers.data"}]}}}"#;
    fs::write(root.join("catalogue/observables.ncl"), definitions)?;
    let catalogue = Catalogue::load(&root)?;
    let dataset = DatasetPlan::compile(&catalogue, "release", "datasets/test")?;
    let registry = Registry::compile(&catalogue)?;
    fs::write(
        root.join("catalogue/observables.ncl"),
        definitions.replace("description=\"original\"", "description=\"changed\""),
    )?;
    let foreign = Registry::compile(&Catalogue::load(&root)?)?;
    fs::remove_dir_all(&root)?;
    Ok(Plans {
        dataset,
        registry,
        foreign,
    })
}
pub(super) fn source() -> Result<ObservationSource> {
    Ok(ObservationSource::new("tenant", "producer", "offset-42")?)
}
pub(super) const PID: &[u8] = br#"{"event":{"dataset":"test.raw","action":"observed","id":"event-1"},"process":{"pid":9007199254740993.0}}"#;
pub(super) const DNS: &[u8] = br#"{"event":{"dataset":"test.raw","action":"observed"},"dns":{"answers":[{"name":"a","data":"1"},{"name":"b","data":"2"}]}}"#;
