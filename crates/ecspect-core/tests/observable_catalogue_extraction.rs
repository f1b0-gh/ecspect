//! Maintained-catalogue behavior fixtures ported from the previous SDK.
//! The loader below uses only this repository's typed Nickel/native APIs.
use ecspect_core::{
    catalogue::{Catalogue, Kind},
    model::observables::ValueSelector,
    observables::Registry as NativeRegistry,
    raw_document::RawDocument,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    path::Path,
    sync::OnceLock,
};

#[derive(Debug, Deserialize, Serialize)]
struct ValueFact {
    value: Value,
    path: String,
    selection: Option<String>,
    target: Option<String>,
}
#[derive(Debug, Deserialize, Serialize)]
struct Occurrence {
    name: String,
    role: Option<String>,
    alternative: usize,
    owner: String,
    components: BTreeMap<String, Vec<ValueFact>>,
    context: BTreeMap<String, Vec<ValueFact>>,
}
#[derive(Debug, Deserialize, Serialize)]
struct Report {
    event_ids: Vec<ValueFact>,
    occurrences: Vec<Occurrence>,
    diagnostics: Vec<Value>,
}
struct Registry(&'static NativeRegistry);
impl Registry {
    fn extract(&self, event: &Value, names: &[&str]) -> Result<Report, Box<dyn Error>> {
        let bytes = serde_json::to_vec(event)?;
        let document = RawDocument::parse(&bytes)?;
        let report = self.0.extract(&document, names, Default::default())?;
        // These compatibility fixtures use bounded ordinary JSON values; exact
        // numeric spellings have separate RawDocument integration regressions.
        Ok(serde_json::from_slice(&serde_json::to_vec(
            &report.extraction,
        )?)?)
    }
}
fn build() -> Result<NativeRegistry, Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let registry = NativeRegistry::compile(&catalogue)?;
    // Object vocabulary grows independently of the retained recipe set. Verify
    // exact provenance identities against its manifest, not a historical count.
    let mut expected: BTreeSet<_> = catalogue
        .entries()
        .filter(|entry| matches!(entry.kind, Kind::NativeObject | Kind::ExtensionObject))
        .map(|entry| entry.id.as_str())
        .collect();
    expected.extend([
        "observables",
        "events/identity/authentication",
        "events/network/network",
        "events/messaging/email",
    ]);
    let actual: BTreeSet<_> = registry
        .sources()
        .iter()
        .map(|source| source.id.as_str())
        .collect();
    if registry.plan().len() != 268
        || actual != expected
        || actual.len() != registry.sources().len()
    {
        return Err(format!(
            "expected 268 recipes with every manifest object, 3 reference contexts and the recipe source; got {} recipes; missing {:?}, unexpected {:?}, duplicate source IDs: {}",
            registry.plan().len(), expected.difference(&actual).collect::<Vec<_>>(),
            actual.difference(&expected).collect::<Vec<_>>(), actual.len() != registry.sources().len()
        ).into());
    }
    Ok(registry)
}
fn registry() -> Result<Registry, Box<dyn Error>> {
    static PLAN: OnceLock<Result<NativeRegistry, String>> = OnceLock::new();
    match PLAN.get_or_init(|| build().map_err(|e| e.to_string())) {
        Ok(plan) => Ok(Registry(plan)),
        Err(message) => Err(message.clone().into()),
    }
}

#[test]
fn ocsf_complements_extract_native_values_without_inventing_other_roles()
-> Result<(), Box<dyn Error>> {
    let registry = registry()?;
    let event = json!({
        "process":{"pid":70000,"entity_id":"instance-1","group":{"id":"42","name":"operators"}},
        "url":{"port":8443}, "host":{"geo":{"country_iso_code":"FR","city_name":"Paris"}},
        "cloud":{"account":{"id":"tenant-1","name":"Tenant"},"instance":{"id":"vm-1"}},
        "container":{"id":"ctr-1","name":"worker","runtime":"containerd","image":{"name":"worker:v1","hash":{"all":["sha256:abcd"]}}},
        "file":{"hash":{"sha384":"hash384","sha512":"hash512"},"pe":{"imphash":"imports"}},
        "threat":{"indicator":{"ecspect":{"indicator":{"subnet":"2001:db8::/32"}}}},
        "entity":{"target":{"id":"unqualified","ecspect":{"script":{"content":"echo test","content_is_truncated":true,"content_untruncated_size":100}}}}
    });
    for (name, component, value) in [
        ("process-pid", "process-pid", json!(70000)),
        ("uri-port", "uri-port", json!(8443)),
        ("country", "country", json!("FR")),
        ("geo-city", "geo-city", json!("Paris")),
        ("group-id", "group-id", json!("42")),
        ("cloud-account-id", "cloud-account-id", json!("tenant-1")),
        ("resource-id", "resource-id", json!("vm-1")),
        ("subnet", "subnet", json!("2001:db8::/32")),
        ("sha384", "hash", json!("hash384")),
        ("imphash", "imphash", json!("imports")),
        ("container", "container-id", json!("ctr-1")),
        ("script", "script-content", json!("echo test")),
    ] {
        let report = registry.extract(&event, &[name])?;
        assert_eq!(report.occurrences.len(), 1, "{name}: {report:?}");
        let values = report.occurrences[0]
            .components
            .get(component)
            .ok_or("component absent")?;
        assert_eq!(values[0].value, value, "{name}");
    }
    let report = registry.extract(&event, &["script"])?;
    assert_eq!(
        report.occurrences[0]
            .context
            .get("entity.target.ecspect.script.content_is_truncated")
            .ok_or("truncation context absent")?[0]
            .value,
        json!(true)
    );
    let ambiguous = registry.extract(
        &event,
        &["credential-id", "iam-role-id", "endpoint-id", "advisory-id"],
    )?;
    assert!(ambiguous.occurrences.is_empty());
    Ok(())
}

#[test]
fn ocsf_identity_references_require_the_right_variant_and_exact_owner() -> Result<(), Box<dyn Error>>
{
    let registry = registry()?;
    for (name, binding, role, root, leaf) in [
        (
            "credential-id",
            "credential_uid",
            "credential",
            "entity.target",
            "id",
        ),
        (
            "iam-role-id",
            "iam_role_uid",
            "iam_role",
            "entity.target",
            "id",
        ),
        (
            "iam-role-name",
            "iam_role_name",
            "iam_role",
            "entity.target",
            "name",
        ),
        (
            "advisory-id",
            "target_advisory_uid",
            "observable_advisory",
            "entity.target",
            "id",
        ),
        ("cve-observed-id", "cve_uid", "cve", "vulnerability", "id"),
        ("cwe-observed-id", "cwe_uid", "cwe", "vulnerability", "id"),
        (
            "endpoint-id",
            "target_endpoint_uid",
            "observable_endpoint",
            "entity.target",
            "id",
        ),
        (
            "resource-id",
            "target_resource_uid",
            "resource",
            "entity.target",
            "id",
        ),
        (
            "resource-name",
            "target_resource_name",
            "resource",
            "entity.target",
            "name",
        ),
    ] {
        let pointer = if root == "vulnerability" {
            "/vulnerability/0"
        } else {
            "/entity/target/0"
        };
        let mut event = json!({"event":{"ecspect":{"observable_observation":[{
            "value_binding":binding,"native_ref":pointer,"value_ref":format!("{pointer}/{leaf}"),"parent_ref":"/event"
        }]}}});
        let owner = json!({"id":"id-1","name":"name-1","ecspect":{"context":{"role":role}}});
        if root == "vulnerability" {
            event["vulnerability"] = json!([owner.clone(), owner]);
        } else {
            event["entity"] = json!({"target":[owner.clone(),owner]});
        }
        let report = registry.extract(&event, &[name])?;
        assert_eq!(report.occurrences.len(), 1, "{name}: {report:?}");
        let value = &report.occurrences[0]
            .components
            .get(name)
            .ok_or("missing selected value")?[0];
        assert_eq!(
            value.target.as_deref(),
            Some(format!("{pointer}/{leaf}").as_str())
        );
        assert_ne!(value.value, json!(format!("{pointer}/{leaf}")));
        event["event"]["ecspect"]["observable_observation"][0]["value_binding"] = json!("seen_ip");
        assert!(
            registry.extract(&event, &[name])?.occurrences.is_empty(),
            "wrong source binding {name}"
        );
        event["event"]["ecspect"]["observable_observation"][0]["value_binding"] = json!(binding);
        // Equal identifier text in another occurrence must not satisfy native_ref.
        let other = pointer.replace("/0", "/1");
        event["event"]["ecspect"]["observable_observation"][0]["value_ref"] =
            json!(format!("{other}/{leaf}"));
        assert!(
            registry.extract(&event, &[name])?.occurrences.is_empty(),
            "cross-owner {name}"
        );
        event["event"]["ecspect"]["observable_observation"][0]["value_ref"] =
            json!(format!("{pointer}/{leaf}"));
        *event
            .pointer_mut(&format!("{pointer}/ecspect/context/role"))
            .ok_or("target role")? = json!("unrelated");
        let changed_role = registry.extract(&event, &[name])?;
        if name.starts_with("resource-") {
            // This selected resource contract admits generic entity targets;
            // it constrains the source binding and owner, not a target subtype.
            assert_eq!(changed_role.occurrences.len(), 1, "{name}");
        } else {
            assert!(changed_role.occurrences.is_empty(), "wrong variant {name}");
        }
    }
    Ok(())
}

#[test]
fn vulnerability_identifiers_need_their_own_enumeration_per_occurrence()
-> Result<(), Box<dyn Error>> {
    let registry = registry()?;
    let event = json!({"vulnerability":[
        {"id":"CVE-2026-12345","enumeration":"CVE"},
        {"id":"CWE-79","enumeration":"CWE"},
        {"id":"CVE-looking-but-unqualified"},
        {"id":"other","enumeration":"vendor"}
    ]});
    for (name, expected, owner) in [
        ("cve-id", "CVE-2026-12345", "/vulnerability/0"),
        ("cwe-id", "CWE-79", "/vulnerability/1"),
    ] {
        let report = registry.extract(&event, &[name])?;
        assert_eq!(report.occurrences.len(), 1);
        assert_eq!(report.occurrences[0].owner, owner);
        assert_eq!(
            report.occurrences[0]
                .components
                .get("vulnerability-id")
                .ok_or("missing identifier")?[0]
                .value,
            json!(expected)
        );
    }
    let ambiguous = registry.extract(
        &json!({"vulnerability":{"id":["a","b"],"enumeration":["CVE","CWE"]}}),
        &["cve-id"],
    )?;
    assert!(ambiguous.occurrences.is_empty());
    Ok(())
}

fn extract(event: Value, names: &[&str]) -> Result<Value, Box<dyn Error>> {
    Ok(serde_json::to_value(registry()?.extract(&event, names)?)?)
}

#[test]
fn extraction_preserves_endpoint_roles_nat_and_original_values() -> Result<(), Box<dyn Error>> {
    let report = extract(
        json!({"source":{"ip":"2001:0db8::1","port":443,
        "nat":{"ip":"192.0.2.8","port":8443}},"destination":{"ip":"198.51.100.2","port":53}}),
        &["ip-port"],
    )?;
    assert_eq!(report["occurrences"].as_array().ok_or("results")?.len(), 3);
    assert_eq!(
        report["occurrences"][0]["components"]["ip"][0]["value"],
        "2001:0db8::1"
    );
    let encoded = report.to_string();
    assert!(encoded.contains("/source/nat/ip"));
    assert_eq!(report["diagnostics"], json!([]));
    Ok(())
}

#[test]
fn independent_leaf_arrays_never_make_composite_pairs() -> Result<(), Box<dyn Error>> {
    let event = json!({"source":{"ip":["192.0.2.1","192.0.2.2"],"port":[80,443]}});
    let report = extract(event.clone(), &["ip-port"])?;
    assert_eq!(report["occurrences"], json!([]));
    assert_eq!(report["diagnostics"][0]["code"], "ambiguous_values");
    let primitive = extract(event, &["ip-src"])?;
    assert_eq!(
        primitive["occurrences"].as_array().ok_or("results")?.len(),
        2
    );
    assert_eq!(
        primitive["occurrences"][1]["components"]["ip-src"][0]["path"],
        "/source/ip/1"
    );
    Ok(())
}

#[test]
fn malformed_scalars_are_diagnosed_without_losing_independent_values() -> Result<(), Box<dyn Error>>
{
    let report = extract(
        json!({"source":{"ip":"not-an-ip","port":"443"},
        "destination":{"ip":"192.0.2.1","port":65536}}),
        &["ip", "port"],
    )?;
    assert_eq!(report["occurrences"].as_array().ok_or("results")?.len(), 1);
    assert_eq!(report["diagnostics"].as_array().ok_or("issues")?.len(), 3);
    assert!(!report["diagnostics"].to_string().contains("not-an-ip"));
    let empty = extract(
        json!({"url":{"query":"","path":null}}),
        &["uri-query", "uri-path"],
    )?;
    assert_eq!(empty["occurrences"].as_array().ok_or("results")?.len(), 1);
    assert_eq!(
        empty["occurrences"][0]["components"]["uri-query"][0]["value"],
        ""
    );
    assert!(
        registry()?
            .extract(&json!({}), &["missing-observable"])
            .is_err()
    );
    Ok(())
}

#[test]
fn dns_conditions_apply_to_each_answer_occurrence() -> Result<(), Box<dyn Error>> {
    let report = extract(
        json!({"dns":{"answers":[
        {"name":"a.example","type":"A","data":"192.0.2.1","ttl":30},
        {"name":"a.example","type":"CNAME","data":"b.example"},
        {"name":"b.example","type":"AAAA","data":"2001:db8::1"}]}}),
        &["domain-ip"],
    )?;
    let rows = report["occurrences"].as_array().ok_or("results")?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["owner"], "/dns/answers/0");
    assert_eq!(rows[1]["owner"], "/dns/answers/2");
    assert_eq!(report["diagnostics"], json!([]));
    Ok(())
}

#[test]
fn mailbox_parts_follow_the_same_input_element() -> Result<(), Box<dyn Error>> {
    let report = extract(
        json!({"email":{"ecspect":{"source":{"to_mailboxes":[
        "\"Doe, Alice\" (team) <alice@example.org>", "Bob <bob@example.org>", "alone@example.org"]}}}}),
        &["email-mailbox-to"],
    )?;
    let rows = report["occurrences"].as_array().ok_or("rows")?;
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0]["components"]["email-mailbox-address"][0]["value"],
        "alice@example.org"
    );
    assert_eq!(
        rows[0]["components"]["email-mailbox-display"][0]["value"],
        "Doe, Alice"
    );
    assert_eq!(
        rows[1]["components"]["email-mailbox-address"][0]["path"],
        "/email/ecspect/source/to_mailboxes/1"
    );
    assert_eq!(report["diagnostics"], json!([]));
    let bad = extract(
        json!({"email":{"ecspect":{"source":{"to_mailboxes":["Friends: a@b, c@d;"]}}}}),
        &["email-mailbox-address"],
    )?;
    assert_eq!(bad["occurrences"], json!([]));
    assert!(!bad["diagnostics"].as_array().ok_or("issues")?.is_empty());
    Ok(())
}

#[test]
fn header_selectors_preserve_duplicates_and_spf_method_scope() -> Result<(), Box<dyn Error>> {
    let registry = registry()?;
    let names: Vec<_> = registry
        .0
        .plan()
        .definitions()
        .iter()
        .filter_map(|(name, def)| {
            let has_selector = def
                .selectors()
                .values()
                .flat_map(|m| m.values())
                .any(|selector| {
                    !matches!(
                        selector,
                        ValueSelector::Mailbox { .. } | ValueSelector::Reference { .. }
                    )
                });
            has_selector.then_some(name.as_str())
        })
        .collect();
    let event = json!({"email":{"ecspect":{"source":{"raw_header":
        "Received: one\r\n\tcontinued\r\nReceived: two\r\nReferences: <a@b> <c@d>\r\nDKIM-Signature: v=1; d=example.org; s=\"key;one\"\r\nAuthentication-Results: mx; dkim=pass smtp.mailfrom=wrong; spf=pass smtp.mailfrom=right@example.org\r\nX-Originating-IP: [192.0.2.5]\r\n"}}}});
    let report = serde_json::to_value(registry.extract(&event, &names)?)?;
    let text = report["occurrences"].to_string();
    for expected in [
        "one continued",
        "two",
        "<a@b>",
        "<c@d>",
        "key;one",
        "right@example.org",
        "192.0.2.5",
    ] {
        assert!(text.contains(expected), "missing {expected}");
    }
    assert!(!text.contains("\"value\":\"wrong\""));
    assert_eq!(report["diagnostics"], json!([]));
    Ok(())
}

#[test]
fn references_extract_only_admitted_targets_and_preserve_both_pointers()
-> Result<(), Box<dyn Error>> {
    let mut event = json!({"email":{"ecspect":{"context":{"role":"source_email"},
        "source":{"smtp_to_refs":["/email/to/address/0","/related/user/0"]}},
        "to":{"address":["alice@example.org"]}},"related":{"user":["other@example.org"]}});
    let report = extract(event.clone(), &["email-rcpt-to"])?;
    assert_eq!(report["occurrences"].as_array().ok_or("rows")?.len(), 1);
    let value = &report["occurrences"][0]["components"]["email-rcpt-to"][0];
    assert_eq!(value["value"], "alice@example.org");
    assert_eq!(value["target"], "/email/to/address/0");
    assert_eq!(value["path"], "/email/ecspect/source/smtp_to_refs/0");
    assert!(!report["diagnostics"].as_array().ok_or("issues")?.is_empty());
    event["email"]["ecspect"]["context"]["role"] = json!("unrelated");
    let inactive = extract(event, &["email-rcpt-to"])?;
    assert_eq!(inactive["occurrences"], json!([]));
    Ok(())
}

#[test]
fn extraction_retains_source_event_identity_without_inventing_it() -> Result<(), Box<dyn Error>> {
    let report = extract(
        json!({"event":{"id":["evt-a","alias-a"]},"source":{"ip":"192.0.2.1"}}),
        &["ip-src"],
    )?;
    assert_eq!(report["event_ids"][0]["value"], "evt-a");
    assert_eq!(report["event_ids"][1]["path"], "/event/id/1");
    assert_eq!(extract(json!({}), &["ip-src"])?["event_ids"], json!([]));
    Ok(())
}

#[test]
fn malformed_ancestors_are_diagnostics_and_optional_fields_keep_core_values()
-> Result<(), Box<dyn Error>> {
    let registry = registry()?;
    let report = registry.extract(&json!({"source":"broken"}), &["ip-src-nat"])?;
    assert!(report.occurrences.is_empty());
    assert!(!report.diagnostics.is_empty());
    let report = registry.extract(&json!({"dns":{"answers":[{"name":"a.example","type":"A","data":"192.0.2.1","ttl":{"broken":true}}]}}), &["domain-ip"])?;
    assert_eq!(report.occurrences.len(), 1);
    // Context is retained as source evidence, not validated as an observable.
    assert_eq!(report.occurrences[0].owner, "/dns/answers/0");
    Ok(())
}

#[test]
fn malformed_mailbox_sibling_does_not_suppress_a_valid_pair() -> Result<(), Box<dyn Error>> {
    let report = registry()?.extract(
        &json!({"email":{"ecspect":{"source":{"to_mailboxes":[
            "Alice <alice@example.org>", "Friends: a@b, c@d;"
        ]}}}}),
        &["email-mailbox-to"],
    )?;
    assert_eq!(report.occurrences.len(), 1);
    assert_eq!(
        report.occurrences[0].components["email-mailbox-address"][0].value,
        "alice@example.org"
    );
    assert!(!report.diagnostics.is_empty());
    Ok(())
}

#[test]
fn object_references_select_only_the_declared_url_occurrence() -> Result<(), Box<dyn Error>> {
    let registry = registry()?;
    let mut event = json!({"email":{"ecspect":{"urls":{"refs":["/url/1"]}}},
        "url":[{"original":"first", "ecspect":{"context":{"role":"source_url"}}},
               {"original":"second", "ecspect":{"context":{"role":"source_url"}}}]});
    let report = registry.extract(&event, &["email-link"])?;
    assert_eq!(report.occurrences.len(), 1);
    let selected = &report.occurrences[0].components["email-link"][0];
    assert_eq!(selected.value, "second");
    assert_eq!(selected.target.as_deref(), Some("/url/1/original"));
    event["url"][1]["ecspect"]["context"]["role"] = json!("unrelated");
    let report = registry.extract(&event, &["email-link"])?;
    assert!(report.occurrences.is_empty());
    assert!(!report.diagnostics.is_empty());
    Ok(())
}

#[test]
fn qualification_network_flows_keep_nat_context_and_require_single_endpoints()
-> Result<(), Box<dyn Error>> {
    let report = extract(
        json!({
            "source":{"ip":"192.0.2.1","port":1234,"nat":{"ip":"10.0.0.1","port":4321}},
            "destination":{"ip":"192.0.2.2","port":443,"nat":{"ip":"10.0.0.2","port":8443}},
            "network":{"transport":"tcp","protocol":"https"}
        }),
        &["network-flow", "network-flow-nat"],
    )?;
    let rows = report["occurrences"].as_array().ok_or("rows")?;
    assert_eq!(rows.len(), 2);
    for (name, component, ip, port_component, port) in [
        ("network-flow", "ip-src", "192.0.2.1", "port-dst", 443),
        (
            "network-flow-nat",
            "ip-src-nat",
            "10.0.0.1",
            "port-dst-nat",
            8443,
        ),
    ] {
        let row = rows.iter().find(|r| r["name"] == name).ok_or("flow")?;
        assert_eq!(row["components"][component][0]["value"], ip);
        assert_eq!(row["components"][port_component][0]["value"], port);
        assert_eq!(row["context"]["network.protocol"][0]["value"], "https");
    }
    let ambiguous = extract(
        json!({"source":{"ip":["192.0.2.1","192.0.2.3"]},
        "destination":{"ip":["192.0.2.2","192.0.2.4"]},"network":{"transport":"tcp"}}),
        &["network-flow"],
    )?;
    assert_eq!(ambiguous["occurrences"], json!([]));
    let optional = extract(
        json!({"source":{"ip":"192.0.2.1","port":"invalid"},
        "destination":{"ip":"192.0.2.2"},"network":{"transport":"udp"}}),
        &["network-flow"],
    )?;
    assert_eq!(optional["occurrences"].as_array().ok_or("rows")?.len(), 1);
    assert!(
        optional["occurrences"][0]["components"]
            .get("port-src")
            .is_none()
    );
    assert!(
        !optional["diagnostics"]
            .as_array()
            .ok_or("issues")?
            .is_empty()
    );
    Ok(())
}

#[test]
fn qualification_accounts_registry_and_certificates_keep_component_owners()
-> Result<(), Box<dyn Error>> {
    let report = extract(
        json!({
            "user":[{"name":"alice","domain":"A"},{"name":"bob","domain":"B"}],
            "registry":{"hive":"HKLM","key":"Software\\Example","value":"enabled","data":{"strings":["one","two"],"type":"REG_MULTI_SZ"}},
            "tls":{"client":{"x509":{"serial_number":"client-1","issuer":{"distinguished_name":"CN=CA-client"},"not_before":"2026-01-01T00:00:00Z"}},
                   "server":{"x509":{"serial_number":"server-2","issuer":{"distinguished_name":"CN=CA-server"},"not_after":"2027-01-01T00:00:00Z"}}}
        }),
        &["account-name", "registry-value", "x509-identity"],
    )?;
    let rows = report["occurrences"].as_array().ok_or("rows")?;
    assert_eq!(rows.len(), 5);
    for (owner, name, component, expected) in [
        ("/user/0", "account-name", "user-domain", "A"),
        ("/user/1", "account-name", "user-name", "bob"),
        (
            "/registry",
            "registry-value",
            "registry-key",
            "Software\\Example",
        ),
        (
            "/tls/client/x509",
            "x509-identity",
            "x509-issuer",
            "CN=CA-client",
        ),
        (
            "/tls/server/x509",
            "x509-identity",
            "x509-serial",
            "server-2",
        ),
    ] {
        let row = rows
            .iter()
            .find(|r| r["owner"] == owner && r["name"] == name)
            .ok_or("owner")?;
        assert_eq!(row["components"][component][0]["value"], expected);
    }
    let row = rows
        .iter()
        .find(|r| r["name"] == "registry-value")
        .ok_or("registry")?;
    assert_eq!(
        row["components"]["registry-data-string"]
            .as_array()
            .ok_or("data")?
            .len(),
        2
    );
    assert_eq!(report["diagnostics"], json!([]));
    Ok(())
}

#[test]
fn qualification_cookie_context_does_not_cross_array_elements() -> Result<(), Box<dyn Error>> {
    let report = extract(
        json!({"event":{"ecspect":{"http_cookies":[
            {"name":"session","value":"a","secure":true,"domain":"one.example"},
            {"name":"session","value":"b","secure":false,"path":"/two"},
            {"name":"broken","value":false,"secure":true}
        ]}}}),
        &["cookie"],
    )?;
    let rows = report["occurrences"].as_array().ok_or("rows")?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["components"]["cookie-value"][0]["value"], "a");
    assert_eq!(rows[1]["components"]["cookie-value"][0]["value"], "b");
    assert_eq!(
        rows[0]["context"]["event.ecspect.http_cookies.secure"][0]["value"],
        true
    );
    assert_eq!(
        rows[1]["context"]["event.ecspect.http_cookies.secure"][0]["value"],
        false
    );
    assert!(rows[1]["components"].get("cookie-domain").is_none());
    assert!(rows[0]["components"].get("cookie-path").is_none());
    assert!(!report["diagnostics"].as_array().ok_or("issues")?.is_empty());
    Ok(())
}

#[test]
fn qualification_hash_labels_and_fingerprint_variants_do_not_infer_missing_types()
-> Result<(), Box<dyn Error>> {
    let report = extract(
        json!({
            "file":{"hash":{"md5":"reported-md5","sha1":"reported-sha1","sha256":"reported-sha256","sha384":"reported-sha384","sha512":"reported-sha512"}},
            "event":{"hash":"untyped-hash","ecspect":{"ja4_fingerprints":[
                {"fingerprint_type":"tls_client","value":"tls-value"},
                {"fingerprint_type":"http_client","value":"http-value"},
                {"fingerprint_type":"other","value":"untyped-value","fingerprint_type_label":"tls_client"}
            ]}}
        }),
        &["md5", "sha1", "sha256", "sha384", "sha512", "ja4", "ja4h"],
    )?;
    let rows = report["occurrences"].as_array().ok_or("rows")?;
    assert_eq!(rows.len(), 7);
    for (name, component, expected) in [
        ("md5", "hash", "reported-md5"),
        ("sha1", "hash", "reported-sha1"),
        ("sha256", "hash", "reported-sha256"),
        ("sha384", "hash", "reported-sha384"),
        ("sha512", "hash", "reported-sha512"),
        ("ja4", "ja4-value", "tls-value"),
        ("ja4h", "ja4-value", "http-value"),
    ] {
        let row = rows
            .iter()
            .find(|r| r["name"] == name)
            .ok_or("specialization")?;
        assert_eq!(row["components"][component][0]["value"], expected);
    }
    assert_eq!(report["diagnostics"], json!([]));
    Ok(())
}

#[test]
fn qualification_filename_hash_pairs_stay_in_the_same_attachment() -> Result<(), Box<dyn Error>> {
    let report = extract(
        json!({
            "file":{"name":"root-without-hash"},
            "email":{"attachments":[
                {"file":{"name":"one","hash":{"md5":"first-hash"}}},
                {"file":{"name":"two","hash":{"sha256":"second-hash"}}}
            ]}
        }),
        &["filename-hash", "filename-md5"],
    )?;
    let rows = report["occurrences"].as_array().ok_or("rows")?;
    assert_eq!(rows.len(), 3);
    for (name, owner, filename, hash) in [
        (
            "filename-hash",
            "/email/attachments/0/file",
            "one",
            "first-hash",
        ),
        (
            "filename-hash",
            "/email/attachments/1/file",
            "two",
            "second-hash",
        ),
        (
            "filename-md5",
            "/email/attachments/0/file",
            "one",
            "first-hash",
        ),
    ] {
        let row = rows
            .iter()
            .find(|r| r["name"] == name && r["owner"] == owner)
            .ok_or("file/hash pair")?;
        assert_eq!(row["components"]["filename"][0]["value"], filename);
        // Algorithm specialization retains the canonical hash component.
        assert_eq!(row["components"]["hash"][0]["value"], hash);
    }
    assert_eq!(report["diagnostics"], json!([]));
    Ok(())
}
