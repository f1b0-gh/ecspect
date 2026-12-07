//! Ownership and exact-token cases for the private connection writer.
use super::*;
use crate::conversion::hash;
use serde_json::{Value, json};

pub(super) fn check_boundaries(
    plan: &ConnectionRecordPlan<'_>,
    fixture: &Value,
) -> Result<(), Error> {
    let project = |source: &[u8], context: &[u8]| {
        plan.project(
            source,
            context,
            &FreshRecordPreconditions {
                source_sha256: hash(source),
                context_sha256: hash(context),
            },
        )
    };
    let source = serde_json::to_vec(&fixture["source"])?;
    let context = serde_json::to_vec(&fixture["context"])?;
    for id in [
        "session-A",
        "connection-A",
        "a0f0b000-1111-4222-8333-000000000001",
    ] {
        let mut old = fixture["context"].clone();
        let mut expected = fixture["expected"].clone();
        old["entity"]["target"][0]["id"] = json!(id);
        expected["entity"]["target"][0]["id"] = json!(id);
        let result = project(&source, &serde_json::to_vec(&old)?)
            .map_err(|e| Error::Invalid(format!("equal unrelated owner: {e}")))?;
        assert_eq!(
            serde_json::from_str::<Value>(&result.candidate)?,
            expected,
            "equal identifiers must not capture owner {id}"
        );
    }

    let prior = json!({"direction_local":true,"session":{
        "binding":"target_session","session_ref":"/entity/target/0",
        "uid_ref":"/entity/target/0/id"
    }});
    let mut old = fixture["context"].clone();
    old["ecspect"]["target"] = json!({"connection_observation":[prior.clone()]});
    let old_bytes = serde_json::to_vec(&old)?;
    assert!(
        plan.native
            .validate(&RawDocument::parse(&old_bytes)?)
            .structure_valid(),
        "existing-reference positive control must be valid before append"
    );
    let mut expected = fixture["expected"].clone();
    expected["ecspect"]["target"]["connection_observation"]
        .as_array_mut()
        .ok_or_else(|| invalid("observations"))?
        .insert(0, prior);
    let result = project(&source, &old_bytes)
        .map_err(|e| Error::Invalid(format!("existing references: {e}")))?;
    assert_eq!(serde_json::from_str::<Value>(&result.candidate)?, expected);
    assert_eq!(
        result.roots[0].target,
        "/ecspect/target/connection_observation/1"
    );

    let mut dangling = old.clone();
    let session = &mut dangling["ecspect"]["target"]["connection_observation"][0]["session"];
    session["session_ref"] = json!("/entity/target/2");
    session["uid_ref"] = json!("/entity/target/2/id/0");
    let dangling_bytes = serde_json::to_vec(&dangling)?;
    let failure = project(&source, &dangling_bytes)
        .err()
        .ok_or_else(|| invalid("future owners cannot repair old references"))?;
    assert!(matches!(failure.reason, Refusal::ContextShape), "{failure}");

    old["entity"]["target"] = old["entity"]["target"][0].clone();
    let session = &mut old["ecspect"]["target"]["connection_observation"][0]["session"];
    session["session_ref"] = json!("/entity/target");
    session["uid_ref"] = json!("/entity/target/id");
    let scalar_bytes = serde_json::to_vec(&old)?;
    assert!(
        plan.native
            .validate(&RawDocument::parse(&scalar_bytes)?)
            .structure_valid(),
        "scalar old references must be valid before proposed wrapping"
    );
    let failure = project(&source, &scalar_bytes)
        .err()
        .ok_or_else(|| invalid("wrapping cannot silently rewrite references"))?;
    assert!(
        matches!(failure.reason, Refusal::TargetInvalid),
        "{failure}"
    );

    let mut exact_context = fixture["context"].clone();
    exact_context["network"]["bytes"] = json!(i64::MAX);
    let exact_context = serde_json::to_string(&exact_context)?
        .replace("9223372036854775807", "922337203685477580700e-2")
        .replace("49152", "4.9152e4");
    let exact_source = std::str::from_utf8(&source)
        .map_err(|e| Error::Invalid(e.to_string()))?
        .replace("9223372036854775808", "123456789012345678901234567890e3");
    let result = project(exact_source.as_bytes(), exact_context.as_bytes())
        .map_err(|e| Error::Invalid(format!("exact numeric tokens: {e}")))?;
    assert!(result.candidate.contains("922337203685477580700e-2"));
    assert!(result.candidate.contains("4.9152e4"));
    let actual = RawDocument::parse(result.candidate.as_bytes())?;
    let flags = actual
        .root()
        .get("ecspect")
        .ok_or_else(|| invalid("ecspect"))?
        .get("target")
        .ok_or_else(|| invalid("target"))?
        .get("connection_observation")
        .ok_or_else(|| invalid("observations"))?
        .items()
        .ok_or_else(|| invalid("array"))?
        .next()
        .ok_or_else(|| invalid("first observation"))?
        .get("tcp_flags_decimal")
        .ok_or_else(|| invalid("decimal"))?;
    assert_eq!(flags.string(), Some("123456789012345678901234567890000"));

    let failure = plan
        .project(
            &source,
            &context,
            &FreshRecordPreconditions {
                source_sha256: String::new(),
                context_sha256: hash(&context),
            },
        )
        .err()
        .ok_or_else(|| invalid("stale original source must refuse"))?;
    assert!(matches!(failure.reason, Refusal::Association));

    let minimal = br#"{"class_uid":4001,"activity_id":1,"connection_info":{"direction_id":4}}"#;
    let mut expected = fixture["context"].clone();
    expected["ecspect"]["target"] = json!({"connection_observation":[{
        "direction_local":true,"network_ref":"/network"
    }]});
    let result = project(minimal, &context)
        .map_err(|e| Error::Invalid(format!("minimal connection: {e}")))?;
    assert_eq!(
        serde_json::from_str::<Value>(&result.candidate)?,
        expected,
        "optional fields must not be fabricated"
    );

    // Input byte limits are tested with real inputs, without allocation instrumentation.
    let over_limit = vec![b' '; BUDGET + 1];
    for (src, ctx) in [
        (over_limit.as_slice(), context.as_slice()),
        (source.as_slice(), over_limit.as_slice()),
    ] {
        let failure = project(src, ctx)
            .err()
            .ok_or_else(|| invalid("oversize original must refuse"))?;
        assert!(matches!(failure.reason, Refusal::OutputLimit));
    }
    println!(
        "writer ownership boundaries: six successful outputs, five refusals; exact numbers preserved"
    );
    Ok(())
}
