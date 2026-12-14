use super::project;
use crate::{Error, conversion::Refusal, raw_document::RawDocument};
use serde_json::json;

const UUID: &str = "6b05d3e0-e9b9-11cf-a3af-00a0c90a7d34";

fn checked(raw: &str, budget: usize) -> Result<Option<super::Projection>, Error> {
    let doc = RawDocument::parse(raw.as_bytes())?;
    project(doc.root(), budget)
        .map_err(|error| Error::Invalid(format!("Unexpected DCE/RPC refusal: {error:?}")))
}

#[test]
fn preserves_rpc_owner_array_order_and_exact_integers() -> Result<(), Error> {
    let raw = format!(
        r#"{{"dce_rpc":{{"command":"BIND","flags":["last","first","last"],"opnum":9223372036854775808,"rpc_interface":{{"uuid":"{UUID}","version":"1.0","ack_reason":-9.223372036854775809e18,"ack_result":2,"vendor/detail":true}}}}}}"#
    );
    let result = checked(&raw, 8192)?
        .ok_or_else(|| Error::Invalid("Expected a complete DCE/RPC projection".into()))?;
    assert_eq!(
        result.value,
        json!({
            "command":"BIND","flags":["last","first","last"],
            "opnum_decimal":"9223372036854775808",
            "interface":{
                "uuid":UUID,"version":"1.0","ack_reason_decimal":"-9223372036854775809","ack_result":2
            }
        })
    );
    assert!(result.fields.iter().any(|pair| {
        pair.source == "/dce_rpc/flags/2" && pair.target == "/event/ecspect/dce_rpc/flags/2"
    }));
    assert!(result.fields.iter().any(|pair| {
        pair.source == "/dce_rpc/rpc_interface/ack_reason"
            && pair.target == "/event/ecspect/dce_rpc/interface/ack_reason_decimal"
    }));
    assert_eq!(
        result.unconverted,
        ["/dce_rpc/rpc_interface/vendor~1detail"]
    );
    Ok(())
}

#[test]
fn distinguishes_absent_owner_and_empty_flags() -> Result<(), Error> {
    assert!(checked("{}", 8192)?.is_none());
    let raw = format!(
        r#"{{"dce_rpc":{{"flags":[],"rpc_interface":{{"uuid":"{UUID}","version":"1"}}}}}}"#
    );
    let result = checked(&raw, 8192)?
        .ok_or_else(|| Error::Invalid("Expected explicit empty flags".into()))?;
    assert_eq!(result.value["flags"], json!([]));
    Ok(())
}

#[test]
fn refuses_missing_or_malformed_reported_members_and_excess_expansion() -> Result<(), Error> {
    for raw in [
        r#"{"dce_rpc":null}"#,
        r#"{"dce_rpc":{"flags":[]}}"#,
        r#"{"dce_rpc":{"rpc_interface":{"uuid":"u","version":"1"}}}"#,
        r#"{"dce_rpc":{"flags":"first","rpc_interface":{"uuid":"u","version":"1"}}}"#,
        r#"{"dce_rpc":{"flags":[3],"rpc_interface":{"uuid":"u","version":"1"}}}"#,
        r#"{"dce_rpc":{"flags":[],"rpc_interface":{"uuid":"u"}}}"#,
        r#"{"dce_rpc":{"flags":[],"rpc_interface":{"uuid":"u","version":"1","ack_result":2.5}}}"#,
    ] {
        let doc = RawDocument::parse(raw.as_bytes())?;
        assert!(
            matches!(project(doc.root(), 8192), Err(Refusal::SourceValue)),
            "{raw}"
        );
    }
    let raw = format!(
        r#"{{"dce_rpc":{{"flags":[],"opnum":1e32766,"rpc_interface":{{"uuid":"{UUID}","version":"1"}}}}}}"#
    );
    let doc = RawDocument::parse(raw.as_bytes())?;
    assert!(matches!(
        project(doc.root(), 8192),
        Err(Refusal::OutputLimit)
    ));
    Ok(())
}
