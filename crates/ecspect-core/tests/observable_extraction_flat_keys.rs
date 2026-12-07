use ecspect_core::{
    Error, model::observables::ObservableCatalogue, observables::Compiler,
    validation::SchemaCompiler,
};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn flat_mixed_and_nested_inputs_have_identical_exact_observable_reports()
-> Result<(), Box<dyn std::error::Error>> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let fields = native.compile(serde_json::from_value(
        json!({"format_version":1,"fields":{
            "process.parent.pid":{},"dns.answers":{"fields":{"name":{},"data":{}}}
        }}),
    )?)?;
    let policy = fields.flat_key_policy()?;
    let declarations: ObservableCatalogue = serde_json::from_value(
        json!({"format_version":1,"observables":{
            "pid":{"value_type":"integer","fields":[{"path":"process.parent.pid","owner":"process.parent"}]},
            "name":{"value_type":"string","fields":[{"path":"dns.answers.name","owner":"dns.answers"}]},
            "data":{"value_type":"string","fields":[{"path":"dns.answers.data","owner":"dns.answers"}]},
            "answer":{"required_observables":["name","data"],"linked_fields":[{"name":"dns.answers.name","data":"dns.answers.data"}]}
        }}),
    )?;
    let plan = Compiler::new(&native)
        .compile(&declarations)
        .map_err(|f| Error::Invalid(format!("{f:?}")))?;
    let mut expected = None;
    for (raw,source) in [
        (br#"{"process.parent.pid":9007199254740993.0,"dns.answers":[{"name":"a","data":"1"},{"name":"b"},{"data":"2"}]}"#.as_slice(),"/process.parent.pid"),
        (br#"{"process":{"parent.pid":9007199254740993.0},"dns":{"answers":[{"name":"a","data":"1"},{"name":"b"},{"data":"2"}]}}"#.as_slice(),"/process/parent.pid"),
        (br#"{"process":{"parent":{"pid":9007199254740993.0}},"dns":{"answers":[{"name":"a","data":"1"},{"name":"b"},{"data":"2"}]}}"#.as_slice(),"/process/parent/pid"),
    ] {
        let document=policy.adapt(raw)?;
        let report=plan.extract(document.document(),&[],Default::default())?;
        assert_eq!(report.occurrences.iter().filter(|o|o.name=="answer").count(),1);
        assert_eq!(document.source_paths("/process/parent/pid"),Some([source.to_owned()].as_slice()));
        let written=serde_json::to_string(&report)?;
        assert!(written.contains("9007199254740993.0"));
        if let Some(expected)=&expected {assert_eq!(expected,&written);} else {expected=Some(written);}
    }
    Ok(())
}
