use crate::{
    Error,
    conversion::{Refusal, network_proxy_reported_context_attachments::ReportedAttachments},
    raw_document::{RawDocument, RawNode},
    validation::SchemaCompiler,
};
use serde_json::{Value, json};
use std::path::PathBuf;

pub(crate) fn run() -> Result<(), Error> {
    let path = std::env::var_os("ECSPECT_PROXY_COMPOSED_FIXTURE")
        .map(PathBuf::from)
        .ok_or_else(|| Error::Invalid("Missing composed Proxy context fixture".into()))?;
    let reference = std::env::var_os("ECSPECT_PROXY_OCSF_REFERENCE")
        .map(PathBuf::from)
        .ok_or_else(|| Error::Invalid("Missing OCSF reference".into()))?;
    let fixture = crate::evaluate(&path, None)?;
    let source = crate::evaluate(&reference, None)?;
    let projector = ReportedAttachments::compile(fixture["projection"].clone(), &source)?;
    let compiler = SchemaCompiler::new(serde_json::from_value(fixture["objects"].clone())?)?;
    let native = compiler.compile(serde_json::from_value(fixture["schema"].clone())?)?;

    let relay = json!({"ecspect":{"proxy":{"context":"proxy_address"}}});
    let context = json!({"related":[{},relay.clone(),relay]});
    let first = RawDocument::parse(br#"{
      "autonomous_system":{"name":"Relay AS","number":9223372036854775808},
      "os":{"name":"Reported OS","type_id":0},
      "hw_info":{"cores":9007199254740993,"cpu_info_list":[]},
      "agent_list":[{"uid":"same","policies":[{"name":"audit","data":{"n":1.230000e-40}}]}],
      "location":{"city":"First","coordinates":[2.1234567890123456789010,48.8500],"pressure_altitude":500}
    }"#)?;
    let second = RawDocument::parse(
        br#"{
      "autonomous_system":{"number":64500},
      "os":{"name":"Other OS","type_id":99},
      "hw_info":{"cores":2},
      "agent_list":[{"uid":"same","policies":[]}],
      "location":{"city":"Second","lat":-7e-3,"aerial_height":232}
    }"#,
    )?;
    let result = projector
        .project(context.clone(), 1, &[first.root(), second.root()])
        .map_err(|why| Error::Invalid(format!("{why:?}")))?;
    let raw = RawDocument::parse(result.candidate.as_bytes())?;
    let validated = native.validate(&raw);
    assert!(validated.is_empty(), "{validated:?}");
    assert_eq!(
        result.excluded,
        [
            (1, "objects.location.attributes.pressure_altitude".into()),
            (2, "objects.location.attributes.aerial_height".into()),
        ]
    );
    let related = raw.root().get("related");
    let first_point = related
        .and_then(|rows| rows.at(1))
        .and_then(|row| row.get("ecspect"))
        .and_then(|row| row.get("proxy_location"))
        .and_then(|row| row.get("location"));
    assert_eq!(
        first_point
            .and_then(|point| point.at(0))
            .and_then(RawNode::number_token),
        Some("2.1234567890123456789010")
    );
    assert_eq!(
        first_point
            .and_then(|point| point.at(1))
            .and_then(RawNode::number_token),
        Some("48.8500")
    );

    let event: Value = serde_json::from_str(&result.candidate)?;
    assert_eq!(event["related"][0], json!({}));
    for (index, as_number) in [(1, json!("9223372036854775808")), (2, json!(64500))] {
        let target = &event["related"][index]["ecspect"];
        let key = if index == 1 {
            "number_decimal"
        } else {
            "number"
        };
        assert_eq!(target["proxy_as"][key], as_number);
        let hardware_ref = target["proxy"]["hardware_ref"]
            .as_str()
            .ok_or_else(|| Error::Invalid("Missing hardware witness".into()))?;
        let agents_ref = target["proxy"]["agents_ref"]
            .as_str()
            .ok_or_else(|| Error::Invalid("Missing agent witness".into()))?;
        let relay_ref = format!("/related/{index}");
        for pointer in [hardware_ref, agents_ref] {
            assert_eq!(
                event
                    .pointer(pointer)
                    .and_then(|row| row["proxy_ref"].as_str()),
                Some(relay_ref.as_str())
            );
        }
        let agents = event
            .pointer(agents_ref)
            .ok_or_else(|| Error::Invalid("Missing agent list".into()))?;
        assert_eq!(agents["agents"][0]["id"], "same");
        if index == 1 {
            assert_eq!(target["proxy_os"]["name"], "Reported OS");
            assert_eq!(
                event.pointer(hardware_ref).map(|row| &row["core_count"]),
                Some(&json!(9007199254740993_i64))
            );
            assert_eq!(
                agents["agents"][0]["policies"][0]["data_json"],
                "{\"n\":1.230000e-40}"
            );
        } else {
            assert_eq!(target["proxy_os"]["name"], "Other OS");
            assert_eq!(target["proxy_location"]["latitude_decimal"], "-7e-3");
            assert_eq!(agents["agents"][0]["policies"], json!([]));
        }
    }

    let mut crossed = event;
    crossed["related"][1]["ecspect"]["proxy"]["agents_ref"] =
        json!("/ecspect/target/proxy_agents/1");
    assert!(
        !native
            .validate(&RawDocument::parse(&serde_json::to_vec(&crossed)?)?)
            .is_empty()
    );
    let refused = RawDocument::parse(br#"{"location":{"city":"Second","lat":90.1}}"#)?;
    assert!(matches!(
        projector.project(context.clone(), 1, &[first.root(), refused.root()]),
        Err(Refusal::SourceValue)
    ));
    assert!(matches!(
        projector.project(context.clone(), 0, &[first.root()]),
        Err(Refusal::Association)
    ));
    assert_eq!(
        context["related"][1]["ecspect"],
        json!({"proxy":{"context":"proxy_address"}})
    );
    println!(
        "Composed Proxy context preserves all five attachment owners, exact location and scope diagnostics"
    );
    Ok(())
}
