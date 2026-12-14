//! End-to-end regressions for the maintained proxy connection registry.
#![forbid(unsafe_code)]

use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path};

fn load(rule: &str) -> Result<ConversionPlan, Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    ConversionPlan::load(&Catalogue::load(&root)?, rule)
}

fn project(plan: &ConversionPlan, source: &Value, context: &Value) -> Result<Value, Error> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let digest = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    let preconditions = FreshRecordPreconditions {
        source_sha256: digest(&source),
        context_sha256: digest(&context),
    };
    let result =
        plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&preconditions))?;
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    let candidate: Option<Value> = result
        .candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()?;
    Ok(json!({"candidate": candidate, "refusal": result.report.refusal}))
}

fn related_address() -> Value {
    json!({
        "hosts": ["proxy.example.test"],
        "ip": ["192.0.2.10"],
        "ecspect": {"proxy": {"context": "proxy_address", "layout": "hostname_address"}}
    })
}

#[test]
fn web_resources_preserves_proxy_leg_without_an_uncontracted_server_reference() -> Result<(), Error>
{
    let plan = load("ocsf.web_resources_activity.proxy_connection_info")?;
    let source = json!({
        "class_uid": 6001, "activity_id": 1,
        "proxy": {"ip": "192.0.2.10", "hostname": "proxy.example.test", "port": 49152},
        "proxy_connection_info": {"uid": "proxy-connection", "direction_id": 1}
    });
    let context = json!({
        "@timestamp": "2026-11-20T12:00:00Z",
        "ecspect": {
            "activity": "create", "class": "content",
            "target": {"network_proxy": {"primary_ref": "/related"}}
        },
        "event": {"category": ["web"], "dataset": "qualification.proxy", "kind": "event"},
        "url": {"full": "https://example.test/observed-resource"},
        "related": related_address()
    });
    let result = project(&plan, &source, &context)?;
    assert!(result["refusal"].is_null(), "{result}");
    let candidate = &result["candidate"];
    let observation = &candidate["event"]["ecspect"]["proxy_connection_observation"][0];
    assert!(observation.is_object(), "{observation}");
    assert!(observation.get("proxy_ref").is_none());
    assert_eq!(
        candidate["ecspect"]["target"]["proxy_connection_network"]["direction"],
        "inbound"
    );
    assert_eq!(candidate["related"], context["related"]);
    assert_eq!(
        candidate["ecspect"]["activity"],
        context["ecspect"]["activity"]
    );
    Ok(())
}

#[test]
fn native_proxy_server_port_must_match_the_bound_source_endpoint() -> Result<(), Error> {
    let plan = load("ocsf.network_activity.proxy_connection_info")?;
    let mut source = json!({
        "class_uid": 4001, "activity_id": 1,
        "proxy": {"ip": "192.0.2.10", "hostname": "proxy.example.test", "port": 49152},
        "proxy_connection_info": {"uid": "proxy-connection", "direction_id": 1}
    });
    let context = json!({
        "@timestamp": "2026-11-29T09:10:11Z",
        "ecspect": {
            "class": "network", "activity": "connection_open",
            "target": {
                "network_proxy": {"primary_ref": "/related"},
                "endpoint_observation": [{
                    "source_kind": "network_endpoint", "native_scope": "source", "native_ref": "/source",
                    "ip_ref": "/source/ip", "hostname_ref": "/source/domain", "port_ref": "/source/port",
                    "proxy_source_ref": "/related"
                }]
            }
        },
        "event": {"kind": "event", "category": ["network"], "dataset": "qualification.proxy"},
        "source": {"ip": "192.0.2.10", "port": 49152, "domain": "proxy.example.test"},
        "destination": {"ip": "198.51.100.20", "port": 443},
        "network": {"protocol": "https", "direction": "outbound", "transport": "tcp", "iana_number": "6", "type": "ipv4"},
        "related": {"ecspect":{"proxy": {
            "context": "proxy_address", "layout": "native_endpoint",
            "endpoint_observation_ref": "/ecspect/target/endpoint_observation/0"
        }}}
    });
    let result = project(&plan, &source, &context)?;
    assert!(result["refusal"].is_null(), "{result}");
    let candidate = &result["candidate"];
    assert_eq!(
        candidate["event"]["ecspect"]["proxy_connection_observation"][0]["proxy_ref"],
        "/related"
    );
    for field in ["source", "destination", "network", "related"] {
        assert_eq!(candidate[field], context[field]);
    }
    source["proxy"]["port"] = json!(443);
    let result = project(&plan, &source, &context)?;
    assert_eq!(result["refusal"], "source_context_identity");
    assert!(result["candidate"].is_null());
    Ok(())
}
