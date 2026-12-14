use ecspect_core::{
    Error,
    model::observables::ObservableCatalogue,
    observables::{
        Compiler, Plan,
        extract::{ExtractionError, ExtractionLimits},
    },
    raw_document::RawDocument,
    validation::SchemaCompiler,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn plan(definitions: Value) -> Result<Plan> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let definitions: ObservableCatalogue =
        serde_json::from_value(json!({"format_version":1,"observables":definitions}))?;
    Ok(Compiler::new(&native)
        .compile(&definitions)
        .map_err(|f| Error::Invalid(format!("{f:?}")))?)
}
fn headers() -> Result<Plan> {
    let mut definitions = serde_json::Map::new();
    for (name, kind, selector) in [
        (
            "origin",
            "ip",
            json!({"kind":"header","name":"X-Originating-IP","part":"ip_literal"}),
        ),
        (
            "ids",
            "string",
            json!({"kind":"header","name":"References","part":"message_ids"}),
        ),
        (
            "dkim",
            "string",
            json!({"kind":"header_parameter","name":"DKIM-Signature","parameter":"s"}),
        ),
        (
            "spf",
            "string",
            json!({"kind":"spf_identity","identity":"mail_from"}),
        ),
    ] {
        definitions.insert(name.into(),json!({"value_type":kind,"fields":[{"path":"event.original","owner":"event","selector":selector}]}));
    }
    plan(Value::Object(definitions))
}
#[test]
fn header_projections_preserve_repeated_tokens_and_quoted_delimiters() -> Result<()> {
    let plan = headers()?;
    let bytes = serde_json::to_vec(
        &json!({"event":{"original":"X-Originating-IP: [IPv6:2001:db8::1]\r\nReferences: (comment) <a@b>\r\n\t<c@d>\r\nReferences: <a@b>\r\nDKIM-Signature: s=\"a;b\"\r\nAuthentication-Results: mx; dkim=pass smtp.mailfrom=wrong; spf=pass\tsmtp.mailfrom=right@example.org\r\n"}}),
    )?;
    let document = RawDocument::parse(&bytes)?;
    let report = plan.extract(&document, &[], Default::default())?;
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    assert_eq!(report.occurrences.len(), 6);
    let values = |name: &str| -> Vec<String> {
        report
            .occurrences
            .iter()
            .filter(|o| o.name == name)
            .flat_map(|o| o.components.values().flatten())
            .filter_map(|v| v.value.string().map(str::to_owned))
            .collect()
    };
    assert_eq!(values("ids"), ["<a@b>", "<c@d>", "<a@b>"]);
    assert_eq!(values("origin"), ["2001:db8::1"]);
    assert_eq!(values("dkim"), ["a;b"]);
    assert_eq!(values("spf"), ["right@example.org"]);
    let ids: Vec<_> = report
        .occurrences
        .iter()
        .filter(|o| o.name == "ids")
        .flat_map(|o| o.components.values().flatten())
        .map(|v| v.selection.as_deref())
        .collect();
    assert_eq!(
        ids,
        [Some("header:1:0"), Some("header:1:1"), Some("header:2:0")]
    );
    Ok(())
}
#[test]
fn malformed_text_is_diagnosed_and_diagnostic_limits_are_atomic() -> Result<()> {
    let plan = headers()?;
    let bytes = serde_json::to_vec(&json!({"event":{"original":"References: <a@b>\n\nbody"}}))?;
    let document = RawDocument::parse(&bytes)?;
    let report = plan.extract(&document, &[], Default::default())?;
    assert!(report.occurrences.is_empty());
    assert_eq!(report.diagnostics.len(), 4);
    assert!(
        report
            .diagnostics
            .iter()
            .all(|d| d.code == "header_body_not_supported")
    );
    assert!(matches!(
        plan.extract(
            &document,
            &[],
            ExtractionLimits {
                diagnostics: 1,
                ..Default::default()
            }
        ),
        Err(ExtractionError::Limit(_))
    ));
    Ok(())
}
#[test]
fn port_and_cidr_domains_do_not_coerce_text_or_discard_host_bits() -> Result<()> {
    let plan = plan(
        json!({"port":{"value_type":"port","fields":[{"path":"source.port","owner":"source"}]},"cidr":{"value_type":"cidr","fields":[{"path":"source.address","owner":"source"}]}}),
    )?;
    let document=RawDocument::parse(br#"{"source":{"port":[0,65535,65536,-1,"22",1.00000000000000001],"address":["192.0.2.7/24","2001:db8::1/128","192.0.2.1/33","bad/24"]}}"#)?;
    let report = plan.extract(&document, &[], Default::default())?;
    assert_eq!(report.occurrences.len(), 4);
    assert_eq!(report.diagnostics.len(), 6);
    let cidrs: Vec<_> = report
        .occurrences
        .iter()
        .filter(|o| o.name == "cidr")
        .flat_map(|o| o.components.values().flatten())
        .filter_map(|v| v.value.string())
        .collect();
    assert_eq!(cidrs, ["192.0.2.7/24", "2001:db8::1/128"]);
    Ok(())
}

#[test]
fn malformed_message_identifiers_are_not_parsed_facts() -> Result<()> {
    let plan = headers()?;
    for token in ["<@>", "<a@>", "<@b>", "<a@b@c>"] {
        let raw =
            serde_json::to_vec(&json!({"event":{"original":format!("References: {token}\n")}}))?;
        let document = RawDocument::parse(&raw)?;
        let report = plan.extract(&document, &["ids"], Default::default())?;
        assert!(report.occurrences.is_empty(), "{token}");
        assert_eq!(report.diagnostics.len(), 1);
        assert_eq!(report.diagnostics[0].code, "malformed_message_id");
    }
    Ok(())
}

#[test]
fn inherited_condition_distinguishes_invalid_values_from_abstention() -> Result<()> {
    let plan = plan(json!({
        "type":{"value_type":"string","fields":[{"path":"dns.answers.type","owner":"dns.answers"}]},
        "data":{"value_type":"string","fields":[{"path":"dns.answers.data","owner":"dns.answers"}]},
        "answer":{"required_observables":["type","data"],"associations":[{"fields":{"type":"dns.answers.type","data":"dns.answers.data"},"conditions":[{"field":"dns.answers.type","equals":"A","comparison":"ascii_case_insensitive"}]}]},
        "alias":{"required_observables":["answer"]}
    }))?;
    for invalid in [json!(7), json!({}), json!(true)] {
        let raw = serde_json::to_vec(&json!({"dns":{"answers":[{"type":invalid,"data":"x"}]}}))?;
        let document = RawDocument::parse(&raw)?;
        let report = plan.extract(&document, &["alias"], Default::default())?;
        assert!(report.occurrences.is_empty());
        assert_eq!(report.diagnostics.len(), 1);
        assert_eq!(report.diagnostics[0].code, "invalid_value");
        assert_eq!(report.diagnostics[0].path, "/dns/answers/0/type");
    }
    for answer in [
        json!({"data":"x"}),
        json!({"type":null,"data":"x"}),
        json!({"type":"AAAA","data":"x"}),
    ] {
        let raw = serde_json::to_vec(&json!({"dns":{"answers":[answer]}}))?;
        let document = RawDocument::parse(&raw)?;
        let report = plan.extract(&document, &["alias"], Default::default())?;
        assert!(report.occurrences.is_empty());
        assert!(report.diagnostics.is_empty());
    }
    Ok(())
}
