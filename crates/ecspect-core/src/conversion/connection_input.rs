//! Admission of complete connection source occurrences before native construction.
//! No target owner, activity or normalization is inferred by this input stage.
use super::{
    RecordTimestamp, SourceObjectSelection, SourceObjectSelector, enumeration, invalid,
    record_groups::timestamps, source_presence,
};
use crate::{
    Error,
    raw_document::{Kind, RawDocument, RawNode},
};
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) const EVIDENCE_PATH: [&str; 2] = ["query_evidence", "connection_info"];
pub(super) const EVIDENCE_TYPE: u64 = 7;

// These are the constructor's supported source domains, not a replacement schema.
// Presence, captions, enum siblings and time contracts are compiled from the reference.
const CONNECTION: &[(&str, &str)] = &[
    ("boundary", "string_t"),
    ("boundary_id", "integer_t"),
    ("community_uid", "string_t"),
    ("direction", "string_t"),
    ("direction_id", "integer_t"),
    ("flag_history", "string_t"),
    ("protocol_name", "string_t"),
    ("protocol_num", "integer_t"),
    ("protocol_ver", "string_t"),
    ("protocol_ver_id", "integer_t"),
    ("session", "object_t"),
    ("tcp_flags", "integer_t"),
    ("uid", "string_t"),
];
// Published 1.10 adds these optional fields. Their presence remains a conversion
// refusal until there is an independently authored native correspondence.
const UNPROJECTED_CONNECTION: &[(&str, &str)] = &[
    ("icmp_code", "integer_t"),
    ("icmp_type", "integer_t"),
    ("icmp_uid", "integer_t"),
];
const UNPROJECTED_SESSION: &[(&str, &str)] = &[("is_elevated", "boolean_t")];
const SESSION: &[(&str, &str)] = &[
    ("count", "integer_t"),
    ("created_time", "timestamp_t"),
    ("created_time_dt", "datetime_t"),
    ("credential_uid", "string_t"),
    ("expiration_reason", "string_t"),
    ("expiration_time", "timestamp_t"),
    ("expiration_time_dt", "datetime_t"),
    ("is_mfa", "boolean_t"),
    ("is_remote", "boolean_t"),
    ("is_vpn", "boolean_t"),
    ("issuer", "string_t"),
    ("terminal", "string_t"),
    ("uid", "string_t"),
    ("uid_alt", "string_t"),
    ("uuid", "uuid_t"),
];
struct Pair {
    code: &'static str,
    label: &'static str,
    prepared: enumeration::Prepared,
}
/// Complete input-family admission; native UUID syntax and target semantics are
/// checked by the eventual native constructor. Original occurrences stay borrowed.
pub struct ConnectionInputPlan {
    selector: SourceObjectSelector,
    evidence_children: Option<BTreeSet<String>>,
    shape: source_presence::Plan,
    pairs: Vec<Pair>,
    times: Vec<(RecordTimestamp, timestamps::Prepared)>,
}
fn check_domains(
    reference: &Value,
    object: &str,
    expected: &[(&str, &str)],
    unprojected: &[(&str, &str)],
) -> Result<(), Error> {
    let attrs = reference["objects"][object]["attributes"]
        .as_object()
        .ok_or_else(|| invalid("connection source attributes missing"))?;
    if attrs.len() != expected.len() + unprojected.len() {
        return Err(invalid(format!(
            "unsupported connection source members in {object}"
        )));
    }
    for &(name, kind) in expected.iter().chain(unprojected) {
        let field = attrs
            .get(name)
            .ok_or_else(|| invalid(format!("missing connection source member {object}.{name}")))?;
        if field["type"] != kind
            || (unprojected.iter().any(|(field, _)| *field == name)
                && field["requirement"] != "optional")
            || !matches!(field.get("is_array"), None | Some(Value::Bool(false)))
            || (!matches!(name, "boundary_id" | "direction_id" | "protocol_ver_id")
                && field.get("enum").is_some())
        {
            return Err(invalid(format!(
                "unsupported connection source domain {object}.{name}"
            )));
        }
    }
    Ok(())
}
fn unknown_members(node: RawNode<'_>, path: &str, expected: &[(&str, &str)]) -> Result<(), Error> {
    if let Some(members) = node.members() {
        for (name, _) in members {
            if !expected.iter().any(|(known, _)| *known == name) {
                let escaped = name.replace('~', "~0").replace('/', "~1");
                return Err(invalid(format!(
                    "unconverted source member {path}/{escaped}"
                )));
            }
        }
    }
    Ok(())
}
impl ConnectionInputPlan {
    /// The caller supplies the independently verified source reference. Fail
    /// closed when a field domain or enum coverage exceeds this constructor.
    pub fn compile(reference: &Value, class: &str, path: &[&str]) -> Result<Self, Error> {
        let selector = SourceObjectSelector::from_reference(reference, class, path)?;
        if selector.object_type() != "network_connection_info" {
            return Err(invalid("connection source object required"));
        }
        let (connection, session) = match super::OcsfRelease::from_reference(reference)? {
            super::OcsfRelease::V1_9_0 => (&[][..], &[][..]),
            super::OcsfRelease::V1_10_0 => (UNPROJECTED_CONNECTION, UNPROJECTED_SESSION),
        };
        check_domains(reference, "network_connection_info", CONNECTION, connection)?;
        check_domains(reference, "session", SESSION, session)?;
        let evidence_children = if class == "evidence_info" && path == EVIDENCE_PATH {
            let evidence = &reference["objects"]["query_evidence"];
            let attrs = &evidence["attributes"];
            let code = &attrs["query_type_id"];
            if code["type"] != "integer_t"
                || code["requirement"] != "required"
                || code["enum"][EVIDENCE_TYPE.to_string()]["caption"] != "Network Connection"
                || attrs["query_type"]["type"] != "string_t"
            {
                return Err(invalid("Network Connection query evidence type required"));
            }
            let alternatives = evidence["constraints"]["just_one"]
                .as_array()
                .filter(|items| !items.is_empty() && items.len() <= 64)
                .ok_or_else(|| invalid("bounded query evidence child alternatives required"))?;
            let children = alternatives
                .iter()
                .map(|child| {
                    child
                        .as_str()
                        .filter(|name| attrs[*name]["type"] == "object_t")
                        .map(str::to_owned)
                        .ok_or_else(|| invalid("unknown query evidence child alternative"))
                })
                .collect::<Result<BTreeSet<_>, _>>()?;
            if children.len() != alternatives.len() || !children.contains(EVIDENCE_PATH[1]) {
                return Err(invalid(
                    "query evidence alternatives must include the connection",
                ));
            }
            Some(children)
        } else {
            None
        };
        let attrs = reference["objects"]["network_connection_info"]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("connection attributes required"))?;
        if attrs["session"]["object_type"] != "session"
            || attrs["direction_id"]["requirement"] != "required"
        {
            return Err(invalid(
                "connection session owner and required direction must be explicit",
            ));
        }
        let mut pairs = Vec::new();
        for (code, label, values) in [
            (
                "boundary_id",
                "boundary",
                vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 99],
            ),
            ("direction_id", "direction", vec![0, 1, 2, 3, 4, 99]),
            ("protocol_ver_id", "protocol_ver", vec![0, 4, 6, 99]),
        ] {
            pairs.push(Pair {
                code,
                label,
                prepared: enumeration::Prepared::compile_pair(
                    attrs,
                    code,
                    label,
                    values.into_iter().collect::<BTreeSet<_>>(),
                    true,
                )?,
            });
        }
        let mut times = Vec::new();
        for (epoch, text) in [
            ("created_time", "created_time_dt"),
            ("expiration_time", "expiration_time_dt"),
        ] {
            // This stage uses the shared paired-source admission only. It does not
            // project the target names carried by the reusable timestamp rule.
            let rule = RecordTimestamp {
                source_field: epoch.into(),
                source_datetime_field: text.into(),
                target_millis: epoch.into(),
                target_datetime: text.into(),
            };
            let prepared = timestamps::Prepared::compile(&rule, reference, "session")?;
            times.push((rule, prepared));
        }
        Ok(Self {
            selector,
            evidence_children,
            shape: source_presence::Plan::compile_projection(
                reference,
                "network_connection_info",
                &[],
            )?,
            pairs,
            times,
        })
    }
    pub fn select<'a>(
        &self,
        source: &'a RawDocument<'_>,
    ) -> Result<SourceObjectSelection<'a>, Error> {
        let selected = self.selector.select(source)?;
        if let Some(children) = &self.evidence_children
            && !selected.occurrences.is_empty()
        {
            let valid_type = source.root().get("query_evidence").is_some_and(|evidence| {
                evidence
                    .get("query_type_id")
                    .and_then(|node| node.number())
                    .and_then(|number| number.as_u64())
                    == Some(EVIDENCE_TYPE)
                    && evidence
                        .get("query_type")
                        .is_none_or(|node| node.string().is_some())
                    && children
                        .iter()
                        .filter(|child| {
                            evidence
                                .get(child)
                                .is_some_and(|node| node.kind() != Kind::Null)
                        })
                        .take(2)
                        .count()
                        == 1
            });
            if !valid_type {
                return Err(invalid(
                    "invalid query_evidence connection classification or child count",
                ));
            }
        }
        for occurrence in &selected.occurrences {
            unknown_members(occurrence.value, &occurrence.pointer, CONNECTION)?;
            if let Some(session) = occurrence.value.get("session") {
                unknown_members(session, &format!("{}/session", occurrence.pointer), SESSION)?;
            }
            self.shape.validate(occurrence.value)?;
            for pair in &self.pairs {
                // Shape admission above has already rejected null and wrong types.
                let id = occurrence
                    .value
                    .get(pair.code)
                    .and_then(|n| n.number())
                    .and_then(|n| n.as_u64());
                let label = occurrence.value.get(pair.label).and_then(|n| n.string());
                pair.prepared.check_pair(id, label).map_err(|reason| {
                    invalid(format!(
                        "connection pair {}/{}: {reason:?}",
                        occurrence.pointer, pair.code
                    ))
                })?;
            }
            if let Some(session) = occurrence.value.get("session") {
                for (rule, prepared) in &self.times {
                    prepared.values(rule, session).map_err(|reason| {
                        invalid(format!(
                            "connection session time {}/session/{}: {reason:?}",
                            occurrence.pointer, rule.source_field
                        ))
                    })?;
                }
            }
        }
        Ok(selected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{env, fs, path::PathBuf};

    #[test]
    fn published_connection_inputs_refuse_each_unprojected_member_at_its_pointer()
    -> Result<(), Error> {
        use crate::conversion::OcsfRelease;
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for release in [OcsfRelease::V1_9_0, OcsfRelease::V1_10_0] {
            let reference = release.load(&root)?;
            let plan =
                ConnectionInputPlan::compile(&reference, "network_activity", &["connection_info"])?;
            let mut input = serde_json::json!({
                "class_uid":4001,"category_uid":4,"activity_id":1,"type_uid":400101,
                "time":1716811200000_i64,"severity_id":1,
                "metadata":{"version":release.version(),"product":{"name":"ECSpect qualification"}},
                "src_endpoint":{"ip":"192.0.2.1"},"dst_endpoint":{"ip":"192.0.2.2"},
                "connection_info":{"direction_id":1,"protocol_name":"tcp","protocol_num":6,"tcp_flags":18}
            });
            let valid = serde_json::to_vec(&input)?;
            let document = RawDocument::parse(&valid)?;
            let result = plan.select(&document)?;
            assert_eq!(result.occurrences.len(), 1);
            assert_eq!(result.occurrences[0].pointer, "/connection_info");
            input["connection_info"]["protocol_name"] = serde_json::json!("icmp");
            input["connection_info"]["protocol_num"] = serde_json::json!(1);
            input["connection_info"]
                .as_object_mut()
                .ok_or_else(|| invalid("missing connection"))?
                .remove("tcp_flags");
            for (name, value) in [("icmp_type", 8), ("icmp_code", 0), ("icmp_uid", 71)] {
                for reported in [serde_json::json!(value), Value::Null] {
                    let mut sample = input.clone();
                    sample["connection_info"][name] = reported;
                    let raw = serde_json::to_vec(&sample)?;
                    let doc = RawDocument::parse(&raw)?;
                    let error = plan
                        .select(&doc)
                        .err()
                        .ok_or_else(|| invalid("unprojected ICMP member admitted"))?;
                    assert!(
                        error.to_string().contains(&format!(
                            "unconverted source member /connection_info/{name}"
                        )),
                        "{error}"
                    );
                }
            }
            for elevated in [
                serde_json::json!(true),
                serde_json::json!(false),
                Value::Null,
            ] {
                let mut sample = input.clone();
                sample["connection_info"]["session"] =
                    serde_json::json!({"uid":"session-A","is_elevated":elevated});
                let raw = serde_json::to_vec(&sample)?;
                let error = plan
                    .select(&RawDocument::parse(&raw)?)
                    .err()
                    .ok_or_else(|| invalid("unprojected session flag admitted"))?;
                assert!(
                    error
                        .to_string()
                        .contains("unconverted source member /connection_info/session/is_elevated"),
                    "{error}"
                );
            }
            if release == OcsfRelease::V1_10_0 {
                for (field, property, changed_value) in [
                    ("icmp_type", "type", serde_json::json!("string_t")),
                    ("icmp_code", "requirement", serde_json::json!("required")),
                    ("icmp_uid", "is_array", serde_json::json!(true)),
                ] {
                    let mut changed = reference.clone();
                    changed["objects"]["network_connection_info"]["attributes"][field][property] =
                        changed_value;
                    assert!(
                        ConnectionInputPlan::compile(
                            &changed,
                            "network_activity",
                            &["connection_info"]
                        )
                        .is_err()
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn connection_input_checks_enum_pairs_dates_presence_and_preserves_exact_tokens()
    -> Result<(), Error> {
        let root = env::var_os("ECSPECT_CONNECTION_TEST_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let reference = crate::evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
        let plan =
            ConnectionInputPlan::compile(&reference, "network_activity", &["connection_info"])?;
        let fixture: Value = serde_json::from_slice(&fs::read(
            root.join("fixtures/conversion/connection-info/network-fixture.json"),
        )?)?;
        let source = &fixture["source"];
        let admit = |value: &Value| -> Result<(), Error> {
            let bytes = serde_json::to_vec(value)?;
            plan.select(&RawDocument::parse(&bytes)?)?;
            Ok(())
        };
        admit(source)?;
        // The compiled reference, not captions guessed from names, defines the pairs.
        let mut positives = 1;
        for field in ["direction_id", "boundary_id", "protocol_ver_id"] {
            let attr = &reference["objects"]["network_connection_info"]["attributes"][field];
            let sibling = attr["sibling"]
                .as_str()
                .ok_or_else(|| invalid("source sibling"))?;
            for (code, entry) in attr["enum"]
                .as_object()
                .ok_or_else(|| invalid("source enum"))?
            {
                let mut candidate = source.clone();
                candidate["connection_info"][field] = json!(
                    code.parse::<u64>()
                        .map_err(|e| invalid(format!("source code: {e}")))?
                );
                candidate["connection_info"][sibling] = if code == "99" {
                    json!("producer-specific")
                } else {
                    entry["caption"].clone()
                };
                admit(&candidate)?;
                positives += 1;
            }
        }
        admit(&json!({"class_uid":4001,"connection_info":{"direction_id":4}}))?;
        admit(&json!({"class_uid":4001,"connection_info":{"direction_id":4,"session":{}}}))?;
        positives += 2;
        let absent = RawDocument::parse(br#"{"class_uid":4001}"#)?;
        let absent = plan.select(&absent)?;
        assert!(absent.occurrences.is_empty());
        assert_eq!(absent.absent, vec!["/connection_info"]);
        let huge = RawDocument::parse(br#"{"class_uid":4001,"connection_info":{"direction_id":4,"tcp_flags":1234567890123456789012345678901234567890,"session":{"count":1e40}}}"#)?;
        let exact = plan.select(&huge)?;
        assert!(
            exact.occurrences[0]
                .value
                .write_compact()?
                .contains("1234567890123456789012345678901234567890")
        );
        assert!(exact.occurrences[0].value.write_compact()?.contains("1e40"));
        positives += 2;
        let mut negatives = 0;
        for (path, value) in [
            ("/connection_info/direction", json!("Inbound")),
            ("/connection_info/boundary", json!(" ")),
            ("/connection_info/protocol_ver", json!("IPv6")),
            (
                "/connection_info/session/created_time_dt",
                json!("2024-10-27T03:33:20.124Z"),
            ),
            (
                "/connection_info/session/expiration_time_dt",
                json!("2024-02-30T00:00:00Z"),
            ),
            ("/connection_info/direction_id", Value::Null),
            ("/connection_info/direction_id", json!(5)),
            ("/connection_info/protocol_num", json!(6.5)),
            ("/connection_info/tcp_flags", json!(true)),
            ("/connection_info/session/count", json!("3")),
            ("/connection_info/session/is_mfa", json!("false")),
            (
                "/connection_info/session/created_time",
                json!(9223372036854775808_u64),
            ),
            ("/connection_info/session/uid", json!(["session-A"])),
            ("/connection_info/session", Value::Null),
            ("/connection_info", json!([])),
            ("/class_uid", json!(4002)),
        ] {
            let mut candidate = source.clone();
            *candidate
                .pointer_mut(path)
                .ok_or_else(|| invalid("fixture member"))? = value;
            assert!(
                admit(&candidate).is_err(),
                "accepted invalid source at {path}"
            );
            negatives += 1;
        }
        let mut missing = source.clone();
        missing["connection_info"]
            .as_object_mut()
            .ok_or_else(|| invalid("source object"))?
            .remove("direction_id");
        assert!(admit(&missing).is_err());
        negatives += 1;
        for path in ["/connection_info", "/connection_info/session"] {
            let mut candidate = source.clone();
            candidate
                .pointer_mut(path)
                .ok_or_else(|| invalid("owner"))?["unexpected_field"] = json!(1);
            let error = admit(&candidate)
                .err()
                .ok_or_else(|| invalid("unknown source member refused"))?;
            assert!(
                error
                    .to_string()
                    .contains(&format!("{path}/unexpected_field")),
                "missing unknown-member path: {error}"
            );
            negatives += 1;
        }
        for member in [
            "community_uid",
            "flag_history",
            "protocol_name",
            "protocol_num",
            "tcp_flags",
            "uid",
        ] {
            let mut changed = reference.clone();
            changed["objects"]["network_connection_info"]["attributes"][member]["type"] =
                json!("boolean_t");
            assert!(
                ConnectionInputPlan::compile(&changed, "network_activity", &["connection_info"])
                    .is_err(),
                "admitted changed source domain {member}"
            );
        }
        for (object, member) in [
            ("network_connection_info", "flag_history"),
            ("session", "credential_uid"),
        ] {
            let mut changed = reference.clone();
            let attrs = changed["objects"][object]["attributes"]
                .as_object_mut()
                .ok_or_else(|| invalid("test source attributes"))?;
            let removed = attrs
                .remove(member)
                .ok_or_else(|| invalid("test source member"))?;
            attrs.insert("renamed".into(), removed);
            assert!(
                ConnectionInputPlan::compile(&changed, "network_activity", &["connection_info"])
                    .is_err(),
                "renamed {object}.{member} admitted"
            );
        }
        println!(
            "connection input cases: {positives} positive, {negatives} negative; six changed and two renamed source domains refused; native construction not exercised"
        );
        Ok(())
    }
}
