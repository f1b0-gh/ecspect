use super::support::{Fixture, hash};
use ecspect_core::{
    Error,
    packages::{Composition, DeprecationAudit, prepare},
};
use serde_json::Value;

fn composition(kind: &str) -> Result<(Fixture, Composition), Error> {
    let f = Fixture::new()?;
    let declaration = format!(
        r#"{{field="dns.ecspect.demo.flag",replacement="container.security_context.privileged",since="V20261120.1",reason="synthetic retirement witness",migration={{kind="{kind}",detail="intent only; semantics unqualified"}}}}"#
    );
    let package = f.package("demo", "", &declaration)?;
    let composed = prepare(&f.base(), &f.plan(&[package])?, &f.0.join("candidate"))?;
    Ok((f, composed))
}

#[test]
fn retirement_reports_observations_without_authorizing_conversion() -> Result<(), Error> {
    let (_fixture, composition) = composition("identity")?;
    let audit = DeprecationAudit::compile(&composition)?;
    let cases = [
        (r#"{}"#, "source_absent"),
        (
            r#"{"dns":{"ecspect":{"demo":{"flag":true}}}}"#,
            "copy_candidate",
        ),
        (
            r#"{"dns":{"ecspect":{"demo":{"flag":true}}},"container":{"security_context":{"privileged":true}}}"#,
            "equal_values",
        ),
        (
            r#"{"dns":{"ecspect":{"demo":{"flag":true}}},"container":{"security_context":{"privileged":false}}}"#,
            "target_conflict",
        ),
        (
            r#"{"dns":{"ecspect":{"demo":{"flag":null}}}}"#,
            "copy_candidate",
        ),
        (
            r#"{"dns":{"ecspect":{"demo":{"flag":null}}},"container":{"security_context":{"privileged":null}}}"#,
            "equal_values",
        ),
        (
            r#"{"dns":{"ecspect":{"demo":{"flag":false}}},"container":{"security_context":{"privileged":null}}}"#,
            "target_conflict",
        ),
    ];
    for (raw, status) in cases {
        let bytes = raw.as_bytes().to_vec();
        let report = serde_json::to_value(audit.audit_raw(&bytes)?)?;
        assert_eq!(report["mode"], "audit_only");
        assert_eq!(report["composition_sha256"], composition.fingerprint()?);
        assert_eq!(report["input_sha256"], hash(raw.as_bytes()));
        assert_eq!(report["findings"][0]["status"], status, "{raw}");
        assert_eq!(report["findings"][0]["package"]["version"], "1.0.0");
        assert_eq!(
            report["findings"][0]["declaration"]["replacement"],
            "container.security_context.privileged"
        );
        assert_eq!(bytes, raw.as_bytes());
        assert_eq!(report, serde_json::to_value(audit.audit_raw(&bytes)?)?);
    }
    Ok(())
}

#[test]
fn retirement_refuses_to_infer_array_occurrences_or_flat_aliases() -> Result<(), Error> {
    let (_fixture, composition) = composition("identity")?;
    let audit = DeprecationAudit::compile(&composition)?;
    let cases = [
        (
            r#"{"dns":null}"#,
            "source_blocked",
            "source",
            "/dns",
            "blocked",
        ),
        (
            r#"{"dns":{"ecspect":"secret value"}}"#,
            "source_blocked",
            "source",
            "/dns/ecspect",
            "blocked",
        ),
        (
            r#"{"dns":[{"ecspect":{"demo":{"flag":true}}},{"ecspect":{"demo":{"flag":false}}}]}"#,
            "occurrence_mapping_required",
            "source",
            "/dns",
            "array_boundary",
        ),
        (
            r#"{"dns":{"ecspect":{"demo":{"flag":true}}},"container":[{"security_context":{"privileged":true}}]}"#,
            "occurrence_mapping_required",
            "replacement",
            "/container",
            "array_boundary",
        ),
        (
            r#"{"dns.ecspect.demo.flag":true}"#,
            "flat_key_compatibility_required",
            "source",
            "/dns.ecspect.demo.flag",
            "dotted_key",
        ),
        (
            r#"{"dns":{"ecspect.demo":{"flag":true}}}"#,
            "flat_key_compatibility_required",
            "source",
            "/dns/ecspect.demo",
            "dotted_key",
        ),
        (
            r#"{"dns":{"ecspect":{"demo":{"flag":true}}},"dns.ecspect.demo.flag":true}"#,
            "flat_key_compatibility_required",
            "source",
            "/dns.ecspect.demo.flag",
            "dotted_key",
        ),
        (
            r#"{"dns":{"ecspect":{"demo":{"flag":true}}},"container.security_context.privileged":true}"#,
            "flat_key_compatibility_required",
            "replacement",
            "/container.security_context.privileged",
            "dotted_key",
        ),
        (
            r#"{"dns":{"ecspect":{"demo":{"flag":true}}},"container":null}"#,
            "target_blocked",
            "replacement",
            "/container",
            "blocked",
        ),
    ];
    for (raw, status, side, pointer, state) in cases {
        let report = serde_json::to_value(audit.audit_raw(raw.as_bytes())?)?;
        let finding = &report["findings"][0];
        assert_eq!(finding["status"], status, "{raw}");
        assert_eq!(finding[side]["pointer"], pointer, "{raw}");
        assert_eq!(finding[side]["state"], state, "{raw}");
        assert!(!report.to_string().contains("secret value"));
    }
    Ok(())
}

#[test]
fn retirement_equality_keeps_exact_numbers_and_leaf_array_associations() -> Result<(), Error> {
    let (_fixture, composition) = composition("identity")?;
    let audit = DeprecationAudit::compile(&composition)?;
    // These values deliberately exceed the declared boolean type: auditing is
    // observation, never schema validation or proof of convertibility.
    let cases = [
        ("null", "null", "equal_values"),
        (r#"{"a.b":1}"#, r#"{"a":{"b":1}}"#, "target_conflict"),
        (r#"{"a\u002eb":1}"#, r#"{"a.b":1}"#, "equal_values"),
        ("9007199254740993", "9007199254740992", "target_conflict"),
        (
            "18446744073709551616",
            "18446744073709551616.0",
            "equal_values",
        ),
        (
            "1.23456789012345678901",
            "1.23456789012345678902",
            "target_conflict",
        ),
        ("-0.0", "0e2", "equal_values"),
        (
            r#"{"a":1,"b":[2,2]}"#,
            r#"{"b":[2.0,2],"a":1e0}"#,
            "equal_values",
        ),
        ("[1,2]", "[2,1]", "target_conflict"),
        ("[1,1]", "[1]", "target_conflict"),
        ("true", "1", "target_conflict"),
    ];
    for (source, target, status) in cases {
        let raw = format!(
            r#"{{"dns":{{"ecspect":{{"demo":{{"flag":{source}}}}}}},"container":{{"security_context":{{"privileged":{target}}}}}}}"#
        );
        let report = serde_json::to_value(audit.audit_raw(raw.as_bytes())?)?;
        assert_eq!(report["findings"][0]["status"], status, "{raw}");
    }
    Ok(())
}

#[test]
fn retirement_manual_intent_is_never_upgraded_by_equal_values() -> Result<(), Error> {
    let (_fixture, composition) = composition("manual")?;
    let audit = DeprecationAudit::compile(&composition)?;
    for raw in [
        br#"{"dns":{"ecspect":{"demo":{"flag":true}}}}"#.as_slice(),
        br#"{"dns":{"ecspect":{"demo":{"flag":true}}},"container":{"security_context":{"privileged":true}}}"#.as_slice(),
    ] {
        let report: Value = serde_json::to_value(audit.audit_raw(raw)?)?;
        assert_eq!(report["findings"][0]["status"], "manual_required");
    }
    Ok(())
}

#[test]
fn retirement_rejects_invalid_or_unbounded_input_without_partial_report() -> Result<(), Error> {
    let (_fixture, composition) = composition("identity")?;
    let audit = DeprecationAudit::compile(&composition)?;
    for raw in [b"null".as_slice(), b"[]", b"{", br#"{"dns":{},"dns":{}}"#] {
        assert!(audit.audit_raw(raw).is_err());
    }
    let oversized = vec![b' '; 1024 * 1024 + 1];
    assert!(audit.audit_raw(&oversized).is_err());
    Ok(())
}

#[test]
fn retirement_parse_errors_do_not_disclose_input_data() -> Result<(), Error> {
    let (_fixture, composition) = composition("identity")?;
    let audit = DeprecationAudit::compile(&composition)?;
    let raw = br#"{"private_key_123\nforged log":0,"private_key_123\nforged log":1}"#;
    let error = audit
        .audit_raw(raw)
        .err()
        .ok_or_else(|| Error::Invalid("duplicate input key was accepted".into()))?;
    // Both Display and the error source chain are common logging paths.
    let mut current: Option<&dyn std::error::Error> = Some(&error);
    while let Some(cause) = current {
        let message = format!("{cause:?} {cause}");
        assert!(!message.contains("private_key_123"));
        assert!(!message.contains("forged log"));
        current = cause.source();
    }
    Ok(())
}
