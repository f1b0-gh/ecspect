//! Pure receipt interpretation; transport absence is not a publication success.
use crate::raw_document::{Kind, RawDocument};
use serde_json::{Value, json};

/// Interpret a raw Bulk response only after bounded, duplicate-free parsing.
///
/// The default RawDocument limits apply to the entire response (including
/// whitespace). Missing, malformed or unsupported responses remain unknown;
/// they never authorize a retry of an uncertain write.
pub fn assess_bulk_raw(expected: &[(&str, &str)], response: Option<(u16, &[u8])>) -> Vec<Value> {
    let Some((200, bytes)) = response else {
        return assess_bulk(expected, None);
    };
    match RawDocument::parse(bytes).and_then(|document| document.to_value_exact()) {
        Ok(body) => assess_bulk(expected, Some((200, &body))),
        Err(_) => expected
            .iter()
            .map(|(index, id)| {
                json!({"status":"unknown","index":index,"id":id,"reason":"invalid-json-response"})
            })
            .collect(),
    }
}

/// Reconcile an uncertain create using exact native JSON values.
///
/// Requires matching index/ID, found=true and an object _source. Numeric
/// spellings may differ when their exact decimal values are equal. Literal
/// keys and array order/multiplicity remain significant. No binary64 projection
/// is used. This readback check does not validate a source schema or certify
/// producer semantics; callers must retain their admitted expected document.
pub fn reconcile_raw(
    index: &str,
    id: &str,
    expected: &RawDocument<'_>,
    response: Option<(u16, &[u8])>,
) -> Value {
    reconcile_raw_with_limits(index, id, expected, response, Default::default())
}

pub(crate) fn reconcile_raw_with_limits(
    index: &str,
    id: &str,
    expected: &RawDocument<'_>,
    response: Option<(u16, &[u8])>,
    limits: crate::raw_document::Limits,
) -> Value {
    let Some((200, bytes)) = response else {
        return json!({"status":"unknown","reason":"no-qualified-readback"});
    };
    let Ok(document) = RawDocument::parse_with_limits(bytes, limits) else {
        return json!({"status":"unknown","reason":"invalid-json-response"});
    };
    let readback = document.root();
    if readback
        .get("error")
        .is_some_and(|node| node.kind() != Kind::Null)
    {
        return json!({"status":"unknown","reason":"contradictory-readback-error"});
    }
    if readback.get("_index").and_then(|node| node.string()) != Some(index)
        || readback.get("_id").and_then(|node| node.string()) != Some(id)
        || readback.get("found").and_then(|node| node.boolean()) != Some(true)
    {
        return json!({"status":"unknown","reason":"readback-identity-or-presence"});
    }
    let Some(source) = readback
        .get("_source")
        .filter(|node| node.kind() == Kind::Object)
    else {
        return json!({"status":"unknown","reason":"readback-source-unavailable"});
    };
    if expected.root().kind() != Kind::Object {
        return json!({"status":"unknown","reason":"invalid-expected-document"});
    }
    if source.same_value(expected.root()) {
        json!({"status":"reconciled","index":index,"id":id})
    } else {
        json!({"status":"conflict","reason":"different-content"})
    }
}

/// Match every result to its requested slot, preserving mixed successes/refusals.
pub fn assess_bulk(expected: &[(&str, &str)], response: Option<(u16, &Value)>) -> Vec<Value> {
    let unknown = |reason: &str| {
        expected
            .iter()
            .map(|(index, id)| json!({"status":"unknown","index":index,"id":id,"reason":reason}))
            .collect()
    };
    let Some((200, body)) = response else {
        return unknown("no-qualified-http-response");
    };
    if !body["error"].is_null() {
        return unknown("contradictory-bulk-error");
    }
    let Some(items) = body["items"]
        .as_array()
        .filter(|items| items.len() == expected.len())
    else {
        return unknown("invalid-item-count");
    };
    let statuses: Option<Vec<_>> = items
        .iter()
        .map(|i| i["create"]["status"].as_u64())
        .collect();
    let Some(statuses) = statuses else {
        return unknown("invalid-create-status");
    };
    if body["errors"] != statuses.iter().any(|s| *s >= 300) {
        return unknown("inconsistent-error-flag");
    }
    items
        .iter()
        .zip(expected)
        .zip(statuses)
        .map(|((item, (index, id)), status)| {
            let single = json!({"errors":status>=300,"items":[item]});
            assess_create(index, id, Some((200, &single)))
        })
        .collect()
}
/// Interpret exactly one Bulk create result against its expected identity.
/// A conflict requires readback; retryable means explicit rejection, not timeout.
pub fn assess_create(index: &str, id: &str, response: Option<(u16, &Value)>) -> Value {
    let Some((200, response)) = response else {
        return json!({"status":"unknown","reason":"no-qualified-http-response"});
    };
    if !response["error"].is_null() {
        return json!({"status":"unknown","reason":"contradictory-bulk-error"});
    }
    let Some(items) = response["items"].as_array().filter(|v| v.len() == 1) else {
        return json!({"status":"unknown","reason":"invalid-item-count"});
    };
    let item = &items[0]["create"];
    if !items[0]
        .as_object()
        .is_some_and(|v| v.len() == 1 && v.contains_key("create"))
    {
        return json!({"status":"unknown","reason":"invalid-action"});
    }
    if item["_index"] != index || item["_id"] != id {
        return json!({"status":"unknown","reason":"identity-mismatch"});
    }
    if item["status"].as_u64().is_some_and(|status| status >= 300) && !item["result"].is_null() {
        return json!({"status":"unknown","reason":"contradictory-rejection-result"});
    }
    let shards = &item["_shards"];
    let successful = shards.get("successful");
    let total = shards.get("total");
    let consistent_shards = successful.is_none_or(|value| value.as_u64().is_some_and(|n| n > 0))
        && total.is_none_or(|value| value.as_u64().is_some_and(|n| n > 0))
        && match (
            successful.and_then(Value::as_u64),
            total.and_then(Value::as_u64),
        ) {
            (Some(successful), Some(total)) => successful <= total,
            _ => true,
        };
    match item["status"].as_u64() {
        Some(201)
            if response["errors"] == false
                && item["result"] == "created"
                && item["error"].is_null()
                && item["_seq_no"].as_u64().is_some()
                && item["_primary_term"].as_u64().is_some_and(|n| n > 0)
                && item["_shards"]["failed"] == 0
                && consistent_shards =>
        {
            json!({"status":"published","index":index,"id":id,"seq_no":item["_seq_no"],"primary_term":item["_primary_term"]})
        }
        Some(409) if response["errors"] == true && item["error"].is_object() => {
            json!({"status":"reconcile","reason":"create-conflict"})
        }
        Some(429) if response["errors"] == true && item["error"].is_object() => {
            json!({"status":"retryable","reason":"explicit-rejection"})
        }
        Some(400 | 401 | 403 | 404 | 413)
            if response["errors"] == true && item["error"].is_object() =>
        {
            json!({"status":"rejected","http_status":item["status"]})
        }
        _ => json!({"status":"unknown","reason":"unqualified-response"}),
    }
}
/// Compare a GET result after an uncertain create. Never treat 409 alone as success.
pub fn reconcile(
    index: &str,
    id: &str,
    expected: &Value,
    response: Option<(u16, &Value)>,
) -> Value {
    let Some((200, readback)) = response else {
        return json!({"status":"unknown","reason":"no-qualified-readback"});
    };
    if !readback["error"].is_null() {
        return json!({"status":"unknown","reason":"contradictory-readback-error"});
    }
    if readback["_index"] != index || readback["_id"] != id || readback["found"] != true {
        return json!({"status":"unknown","reason":"readback-identity-or-presence"});
    }
    let Some(source) = readback.get("_source").filter(|v| v.is_object()) else {
        return json!({"status":"unknown","reason":"readback-source-unavailable"});
    };
    if !expected.is_object() {
        return json!({"status":"unknown","reason":"invalid-expected-document"});
    }
    if source == expected {
        json!({"status":"reconciled","index":index,"id":id})
    } else {
        json!({"status":"conflict","reason":"different-content"})
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_bulk_preserves_partial_success_and_identity() {
        let response = json!({"errors":true,"items":[
            {"create":{"_index":"i","_id":"a","status":201,"result":"created","_seq_no":0,"_primary_term":1,"_shards":{"failed":0}}},
            {"create":{"_index":"i","_id":"b","status":400,"error":{"type":"bad"}}}]});
        let result = assess_bulk(&[("i", "a"), ("i", "b")], Some((200, &response)));
        assert_eq!(result[0]["status"], "published");
        assert_eq!(result[1]["status"], "rejected");
        let result = assess_bulk(&[("i", "b"), ("i", "a")], Some((200, &response)));
        assert!(result.iter().all(|r| r["status"] == "unknown"));
        assert_eq!(
            assess_bulk(&[("i", "a")], Some((200, &response)))[0]["status"],
            "unknown"
        );
    }
    #[test]
    fn receipts_require_identity_and_complete_success() {
        let mut r = json!({"errors":false,"items":[{"create":{"_index":"i","_id":"1","status":201,"result":"created","_seq_no":0,"_primary_term":1,"_shards":{"failed":0}}}]});
        assert_eq!(
            assess_create("i", "1", Some((200, &r)))["status"],
            "published"
        );
        assert_eq!(
            assess_create("i", "2", Some((200, &r)))["status"],
            "unknown"
        );
        assert_eq!(assess_create("i", "1", None)["status"], "unknown");
        assert_eq!(
            assess_create("i", "1", Some((503, &r)))["status"],
            "unknown"
        );
        r["items"][0]["create"]["_seq_no"] = Value::Null;
        assert_eq!(
            assess_create("i", "1", Some((200, &r)))["status"],
            "unknown"
        );
        for (code, status) in [
            (409, "reconcile"),
            (429, "retryable"),
            (400, "rejected"),
            (503, "unknown"),
        ] {
            let r = json!({"errors":true,"items":[{"create":{"_index":"i","_id":"1","status":code,"error":{"type":"test"}}}]});
            assert_eq!(assess_create("i", "1", Some((200, &r)))["status"], status);
        }
    }
    #[test]
    fn missing_readback_source_is_unknown() {
        for source in [json!({"x":1}), Value::Null] {
            let missing = json!({"_index":"i","_id":"1","found":true});
            assert_eq!(
                reconcile("i", "1", &source, Some((200, &missing)))["status"],
                "unknown"
            );
        }
    }
    #[test]
    fn conflicts_require_same_content() {
        let source = json!({"x":1});
        let readback = json!({"_index":"i","_id":"1","found":true,"_source":source});
        assert_eq!(
            reconcile("i", "1", &source, Some((200, &readback)))["status"],
            "reconciled"
        );
        assert_eq!(
            reconcile("i", "1", &json!({"x":2}), Some((200, &readback)))["status"],
            "conflict"
        );
    }
}
