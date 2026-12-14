use ecspect_core::{
    Error,
    publication::{assess_bulk_raw, reconcile_raw},
    raw_document::RawDocument,
};
use serde_json::{Value, json};

fn readback(source: &str) -> String {
    format!(r#"{{"_index":"logs","_id":"one","found":true,"_source":{source}}}"#)
}

#[test]
fn native_readback_compares_exact_values_without_binary_rounding() -> Result<(), Error> {
    for (expected, same, different) in [
        (
            r#"{"n":9007199254740993.1}"#,
            r#"{"n":90071992547409931e-1}"#,
            r#"{"n":9007199254740993.2}"#,
        ),
        (
            r#"{"n":18446744073709551615}"#,
            r#"{"n":18446744073709551615.0}"#,
            r#"{"n":18446744073709551616}"#,
        ),
        (r#"{"n":1e400}"#, r#"{"n":10e399}"#, r#"{"n":1e399}"#),
        (r#"{"n":1e-400}"#, r#"{"n":10e-401}"#, r#"{"n":0}"#),
        (r#"{"n":-0}"#, r#"{"n":0.0}"#, r#"{"n":0.1}"#),
    ] {
        let expected = RawDocument::parse(expected.as_bytes())?;
        assert_eq!(
            reconcile_raw(
                "logs",
                "one",
                &expected,
                Some((200, readback(same).as_bytes()))
            )["status"],
            "reconciled"
        );
        assert_eq!(
            reconcile_raw(
                "logs",
                "one",
                &expected,
                Some((200, readback(different).as_bytes()))
            )["status"],
            "conflict"
        );
    }
    Ok(())
}

#[test]
fn native_readback_preserves_array_associations_and_literal_keys() -> Result<(), Error> {
    let raw = r#"{"a.b":1,"items":[{"ip":"a","port":1},{"ip":"b","port":2}]}"#;
    let expected = RawDocument::parse(raw.as_bytes())?;
    let same = r#"{"items":[{"port":1,"ip":"a"},{"port":2,"ip":"b"}],"a.b":1}"#;
    assert_eq!(
        reconcile_raw(
            "logs",
            "one",
            &expected,
            Some((200, readback(same).as_bytes()))
        )["status"],
        "reconciled"
    );
    for changed in [
        r#"{"a":{"b":1},"items":[{"ip":"a","port":1},{"ip":"b","port":2}]}"#,
        r#"{"a.b":1,"items":[{"ip":"b","port":2},{"ip":"a","port":1}]}"#,
        r#"{"a.b":1,"items":[{"ip":"a","port":2},{"ip":"b","port":1}]}"#,
        r#"{"a.b":1,"items":[{"ip":"a","port":1}]}"#,
    ] {
        assert_eq!(
            reconcile_raw(
                "logs",
                "one",
                &expected,
                Some((200, readback(changed).as_bytes()))
            )["status"],
            "conflict"
        );
    }
    Ok(())
}

#[test]
fn native_readback_refuses_ambiguous_or_missing_evidence() -> Result<(), Error> {
    let expected = RawDocument::parse(br#"{"n":1}"#)?;
    for body in [
        r#"{"_index":"logs","_id":"one","found":false,"found":true,"_source":{"n":1}}"#,
        r#"{"_index":"logs","_id":"one","found":true,"_source":{"n":2,"\u006e":1}}"#,
        r#"{"_index":"logs","_id":"one","found":true}"#,
        r#"{"_index":"logs","_id":"one","found":true,"_source":null}"#,
        r#"{"_index":"logs","_id":"one","found":true,"_source":[]}"#,
        r#"{"_index":"other","_id":"one","found":true,"_source":{"n":1}}"#,
        r#"{"_index":"logs","_id":"other","found":true,"_source":{"n":1}}"#,
        r#"{"_index":"logs","_id":"one","found":false,"_source":{"n":1}}"#,
        r#"{"_index":"logs","_id":"one","found":"true","_source":{"n":1}}"#,
        r#"{"_index":"logs","_id":"one","found":true,"_source":{"n":1}} {}"#,
    ] {
        assert_eq!(
            reconcile_raw("logs", "one", &expected, Some((200, body.as_bytes())))["status"],
            "unknown",
            "{body}"
        );
    }
    for status in [201, 404, 409, 429, 503] {
        assert_eq!(
            reconcile_raw(
                "logs",
                "one",
                &expected,
                Some((status, readback(r#"{"n":1}"#).as_bytes()))
            )["status"],
            "unknown"
        );
    }
    assert_eq!(
        reconcile_raw("logs", "one", &expected, None)["status"],
        "unknown"
    );
    let scalar = RawDocument::parse(b"1")?;
    assert_eq!(
        reconcile_raw(
            "logs",
            "one",
            &scalar,
            Some((200, readback(r#"{"n":1}"#).as_bytes()))
        )["status"],
        "unknown"
    );
    Ok(())
}

fn success(id: &str) -> Value {
    json!({"create":{"_index":"logs","_id":id,"status":201,"result":"created","_seq_no":0,"_primary_term":1,"_shards":{"failed":0}}})
}

#[test]
fn native_bulk_keeps_each_explicit_outcome_and_request_order() -> Result<(), Error> {
    let mut items = vec![success("a")];
    let ids = ["a", "b", "c", "d", "e"];
    for (id, status) in ids[1..].iter().zip([400, 409, 429, 503]) {
        items.push(
            json!({"create":{"_index":"logs","_id":id,"status":status,"error":{"type":"test"}}}),
        );
    }
    let body = serde_json::to_vec(&json!({"errors":true,"items":items}))?;
    let expected: Vec<_> = ids.iter().map(|id| ("logs", *id)).collect();
    let result = assess_bulk_raw(&expected, Some((200, &body)));
    assert_eq!(
        result
            .iter()
            .map(|r| r["status"].as_str())
            .collect::<Vec<_>>(),
        vec![
            Some("published"),
            Some("rejected"),
            Some("reconcile"),
            Some("retryable"),
            Some("unknown")
        ]
    );
    let reversed: Vec<_> = expected.into_iter().rev().collect();
    let reversed_result = assess_bulk_raw(&reversed, Some((200, &body)));
    assert_eq!(reversed_result[0]["status"], "unknown");
    assert_eq!(reversed_result[4]["status"], "unknown");
    Ok(())
}

#[test]
fn native_bulk_refuses_duplicate_json_before_interpretation() -> Result<(), Error> {
    let item = serde_json::to_string(&success("one"))?;
    let valid = format!(r#"{{"errors":false,"items":[{item}]}}"#);
    assert_eq!(
        assess_bulk_raw(&[("logs", "one")], Some((200, valid.as_bytes())))[0]["status"],
        "published"
    );
    for body in [
        format!(r#"{{"errors":true,"errors":false,"items":[{item}]}}"#),
        valid.replace(r#""status":201"#, r#""status":400,"status":201"#),
        valid.replace(r#""_id":"one""#, r#""_id":"other","\u005fid":"one""#),
        format!(r#"{{"errors":false,"items":[],"items":[{item}]}}"#),
        valid.replace(r#""errors":false"#, r#""errors":true"#),
        valid.replace(r#""items":["#, r#""items":[{"delete":{}},"#),
    ] {
        assert_eq!(
            assess_bulk_raw(&[("logs", "one")], Some((200, body.as_bytes())))[0]["status"],
            "unknown",
            "{body}"
        );
    }
    Ok(())
}

#[test]
fn native_response_limits_refuse_before_confirmation() -> Result<(), Error> {
    let expected = RawDocument::parse(br#"{"n":1}"#)?;
    let huge = format!("{}{}", " ".repeat(1024 * 1024), readback(r#"{"n":1}"#));
    assert_eq!(
        reconcile_raw("logs", "one", &expected, Some((200, huge.as_bytes())))["status"],
        "unknown"
    );
    let item = serde_json::to_string(&success("one"))?;
    let bulk = format!(
        r#"{}{{"errors":false,"items":[{item}]}}"#,
        " ".repeat(1024 * 1024)
    );
    assert_eq!(
        assess_bulk_raw(&[("logs", "one")], Some((200, bulk.as_bytes())))[0]["status"],
        "unknown"
    );
    let nested = format!(r#"{{"n":{}0{}}}"#, "[".repeat(65), "]".repeat(65));
    assert_eq!(
        reconcile_raw(
            "logs",
            "one",
            &expected,
            Some((200, readback(&nested).as_bytes()))
        )["status"],
        "unknown"
    );
    Ok(())
}
