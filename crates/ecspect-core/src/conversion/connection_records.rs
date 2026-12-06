//! Atomic ordinary connection construction from admitted original occurrences.
use super::{
    AnchoredIntegerDecimal, AnchoredRecordInteger, ConnectionInputPlan, FreshRecordPreconditions,
    Refusal, SourceObjectSelector,
    anchored_records::{RecordPair, integers},
    connection_input::{EVIDENCE_PATH, EVIDENCE_TYPE},
    connection_scope::{ConnectionScope, EVIDENCE_LINK, EVIDENCE_OWNER, EndpointlessSource},
    hash, invalid,
    reference_value_groups::bounded_json,
};
use crate::{
    Error,
    model::relations::ValueType,
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{Kind, RawDocument, RawNode},
    validation::{LinkedRecordValue, ValidationPlan},
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    net::IpAddr,
};
const BUDGET: usize = 1024 * 1024;
const SOURCE_CLASSIFICATION: &str = "event.ecspect.source_schema.classification.schema_class";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    source_path: Vec<String>,
    source_activity: u64,
    target_class: Option<String>,
    target_activity: Option<String>,
    target_collection: String,
    network_path: String,
    entity_collection: String,
    boundary_values: BTreeMap<u64, String>,
    direction_values: BTreeMap<u64, String>,
    protocol_version_values: BTreeMap<u64, String>,
    bindings: BTreeMap<String, String>,
}
pub struct ConnectionRecordPlan<'a> {
    prepared: Prepared,
    native: &'a ValidationPlan,
}
pub(super) struct Prepared {
    declaration: Declaration,
    scope: ConnectionScope,
    proxy_source: bool,
    evidence: bool,
    endpointless: Option<EndpointlessSource>,
    input: ConnectionInputPlan,
    tcp: AnchoredRecordInteger,
}
#[derive(Debug, Serialize)]
pub struct ConnectionReference {
    pub binding: String,
    pub reference: String,
    pub target: String,
}
#[derive(Debug, Serialize)]
pub struct ConnectionRecordResult {
    pub candidate: String,
    pub source_sha256: String,
    pub context_sha256: String,
    pub candidate_sha256: String,
    pub roots: Vec<RecordPair>,
    pub fields: Vec<RecordPair>,
    pub references: Vec<ConnectionReference>,
    pub absent: Vec<String>,
    pub context_relocations: Vec<RecordPair>,
}
#[derive(Debug)]
pub struct ConnectionRecordFailure {
    pub reason: Refusal,
    pub cause: Option<Error>,
}
impl From<Refusal> for ConnectionRecordFailure {
    fn from(reason: Refusal) -> Self {
        Self {
            reason,
            cause: None,
        }
    }
}
impl std::fmt::Display for ConnectionRecordFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.reason)?;
        if let Some(cause) = &self.cause {
            write!(f, ": {cause}")?;
        }
        Ok(())
    }
}
impl std::error::Error for ConnectionRecordFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.cause.as_ref().map(|e| e as &dyn std::error::Error)
    }
}
fn failed(reason: Refusal, cause: Error) -> ConnectionRecordFailure {
    ConnectionRecordFailure {
        reason,
        cause: Some(cause),
    }
}
fn pointer(path: &str) -> String {
    format!("/{}", path.replace('.', "/"))
}
fn get<'a>(mut node: RawNode<'a>, path: &str) -> Option<RawNode<'a>> {
    for part in path.split('.') {
        node = node.get(part)?;
    }
    Some(node)
}
fn pool(node: Option<RawNode<'_>>) -> Result<(usize, bool), Refusal> {
    match node {
        None => Ok((0, false)),
        Some(n) if n.kind() == Kind::Object => Ok((1, true)),
        Some(n) => n
            .items()
            .map(|v| (v.len(), false))
            .ok_or(Refusal::ContextShape),
    }
}
fn text(node: RawNode<'_>, name: &str) -> Result<Option<String>, Refusal> {
    node.get(name)
        .map(|v| v.string().map(str::to_owned).ok_or(Refusal::SourceValue))
        .transpose()
}
fn code(node: RawNode<'_>, name: &str) -> Option<u64> {
    node.get(name)
        .and_then(|v| v.number())
        .and_then(|n| n.as_u64())
}
fn scalar(node: RawNode<'_>) -> Result<Value, Refusal> {
    match node.kind() {
        Kind::String => node.string().map(|s| Value::String(s.into())),
        Kind::Bool => node.boolean().map(Value::Bool),
        Kind::Number => node.number().and_then(|v| v.as_i64()).map(Value::from),
        _ => None,
    }
    .ok_or(Refusal::SourceValue)
}
fn decimal(node: RawNode<'_>) -> Result<String, Refusal> {
    node.number()
        .filter(|n| n.is_integer())
        .ok_or(Refusal::SourceValue)?
        .integer_text(32766)
        .ok_or(Refusal::OutputLimit)
}
fn indexed_pointer(path: &str, prefix: &str) -> Option<usize> {
    let tail = path.strip_prefix(prefix)?;
    let index = tail.parse::<usize>().ok()?;
    (index.to_string() == tail).then_some(index)
}

struct ProxyWitnesses<'a> {
    ip: Option<&'a str>,
    host: Option<&'a str>,
    port: Option<u16>,
}

fn native_proxy_witnesses<'a>(
    context: RawNode<'a>,
    selected: RawNode<'a>,
    owner: &str,
) -> Result<ProxyWitnesses<'a>, Refusal> {
    let index = get(selected, "ecspect.proxy.endpoint_observation_ref")
        .and_then(RawNode::string)
        .and_then(|path| indexed_pointer(path, "/ecspect/target/endpoint_observation/"))
        .ok_or(Refusal::SourceContextIdentity)?;
    let endpoint = get(context, "ecspect.target.endpoint_observation")
        .and_then(|records| records.at(index))
        .ok_or(Refusal::SourceContextIdentity)?;
    if endpoint.get("proxy_source_ref").and_then(RawNode::string) != Some(owner) {
        return Err(Refusal::SourceContextIdentity);
    }
    let side = endpoint
        .get("native_scope")
        .and_then(RawNode::string)
        .filter(|side| matches!(*side, "source" | "destination"))
        .ok_or(Refusal::SourceContextIdentity)?;
    let root = format!("/{side}");
    if endpoint.get("native_ref").and_then(RawNode::string) != Some(root.as_str()) {
        return Err(Refusal::SourceContextIdentity);
    }
    let record = context.get(side).ok_or(Refusal::SourceContextIdentity)?;
    let member = |reference, field| {
        let path = format!("{root}/{field}");
        (endpoint.get(reference).and_then(RawNode::string) == Some(path.as_str()))
            .then(|| record.get(field))
            .flatten()
    };
    Ok(ProxyWitnesses {
        ip: member("ip_ref", "ip").and_then(RawNode::string),
        host: member("hostname_ref", "domain").and_then(RawNode::string),
        port: member("port_ref", "port")
            .and_then(|node| node.number())
            .and_then(|number| number.as_u64())
            .and_then(|port| u16::try_from(port).ok()),
    })
}

fn proxy_server_ref<'a>(
    source: RawNode<'_>,
    context: RawNode<'a>,
) -> Result<Option<&'a str>, Refusal> {
    let Some(server) = source.get("proxy") else {
        return Ok(None);
    };
    if server.kind() != Kind::Object {
        return Err(Refusal::SourceValue);
    }
    let ip = text(server, "ip")?
        .map(|value| value.parse::<IpAddr>().map_err(|_| Refusal::SourceValue))
        .transpose()?;
    let host = text(server, "hostname")?;
    if ip.is_none() && host.as_deref().is_none_or(str::is_empty) {
        return Err(Refusal::SourceContextIdentity);
    }

    let reference = get(context, "ecspect.target.network_proxy.primary_ref")
        .and_then(RawNode::string)
        .ok_or(Refusal::SourceContextIdentity)?;
    let related = context
        .get("related")
        .ok_or(Refusal::SourceContextIdentity)?;
    let selected = if reference == "/related" {
        Some(related)
    } else {
        indexed_pointer(reference, "/related/").and_then(|position| related.at(position))
    }
    .ok_or(Refusal::SourceContextIdentity)?;
    if get(selected, "ecspect.proxy.context").and_then(RawNode::string) != Some("proxy_address") {
        return Err(Refusal::SourceContextIdentity);
    }
    let witnesses = if get(selected, "ecspect.proxy.layout").and_then(RawNode::string)
        == Some("native_endpoint")
    {
        let witnesses = native_proxy_witnesses(context, selected, reference)?;
        if let Some(port) = server.get("port") {
            let port = port
                .number()
                .and_then(|number| number.as_u64())
                .and_then(|port| u16::try_from(port).ok())
                .ok_or(Refusal::SourceValue)?;
            if witnesses.port != Some(port) {
                return Err(Refusal::SourceContextIdentity);
            }
        }
        witnesses
    } else {
        ProxyWitnesses {
            ip: selected
                .get("ip")
                .and_then(|values| values.at(0))
                .and_then(RawNode::string),
            host: selected
                .get("hosts")
                .and_then(|values| values.at(0))
                .and_then(RawNode::string),
            port: None,
        }
    };
    if ip.is_some_and(|source_ip| {
        witnesses.ip.and_then(|value| value.parse::<IpAddr>().ok()) != Some(source_ip)
    }) || host
        .as_deref()
        .is_some_and(|source_host| source_host.is_empty() || witnesses.host != Some(source_host))
    {
        return Err(Refusal::SourceContextIdentity);
    }
    Ok(Some(reference))
}

struct Draft<'a, 'd> {
    declaration: &'a Declaration,
    scope: &'a ConnectionScope,
    original: RawNode<'d>,
    observation: String,
    fields: Vec<RecordPair>,
    references: Vec<ConnectionReference>,
    writes: BTreeMap<String, Value>,
    entities: Vec<Value>,
}
impl Draft<'_, '_> {
    fn pair(&mut self, source: String, target: String) {
        self.fields.push(RecordPair { source, target });
    }
    fn link(&mut self, local: &str, target: String) -> Result<Value, Refusal> {
        let binding = self
            .declaration
            .bindings
            .get(local)
            .ok_or(Refusal::Representation)?
            .clone();
        self.references.push(ConnectionReference {
            binding,
            reference: format!("{}/{}", self.observation, local.replace('.', "/")),
            target: target.clone(),
        });
        Ok(Value::String(target))
    }
    fn copy(
        &mut self,
        source: RawNode<'_>,
        names: &[(&str, &str)],
        sp: &str,
        tp: &str,
        values: &mut Map<String, Value>,
    ) -> Result<(), Refusal> {
        for (from, to) in names {
            if let Some(value) = source.get(from) {
                values.insert((*to).into(), scalar(value)?);
                self.pair(format!("{sp}/{from}"), format!("{tp}/{to}"));
            }
        }
        Ok(())
    }
    fn carrier(
        &mut self,
        source: String,
        leaf: &str,
        value: String,
        reference: &str,
        values: &mut Map<String, Value>,
    ) -> Result<(), Refusal> {
        let path = format!("{}.{leaf}", self.declaration.network_path);
        if let Some(existing) = get(self.original, &path) {
            if existing.string() != Some(value.as_str()) {
                return Err(Refusal::TargetConflict);
            }
        } else {
            self.writes.insert(path.clone(), Value::String(value));
        }
        values.insert(reference.into(), self.link(reference, pointer(&path))?);
        self.pair(source, pointer(&path));
        Ok(())
    }
    fn session(&mut self, source: RawNode<'_>, sp: &str, index: usize) -> Result<Value, Refusal> {
        let tp = format!("{}/{}", pointer(&self.declaration.entity_collection), index);
        let metadata = format!("{}/session", self.observation);
        let mut entity = Map::new();
        entity.insert(
            "ecspect".into(),
            json!({"context":{"role":self.scope.session_role}}),
        );
        entity.insert("type".into(), json!(["session"]));
        let mut values = Map::new();
        values.insert("binding".into(), json!("target_session"));
        values.insert(
            "session_ref".into(),
            self.link("session.session_ref", tp.clone())?,
        );
        self.pair(sp.into(), tp.clone());
        let uid = text(source, "uid")?;
        let uuid = text(source, "uuid")?;
        match (uid, uuid) {
            (Some(uid), Some(uuid)) if uid != uuid => {
                entity.insert("id".into(), json!([uid, uuid]));
                for (i, name) in ["uid", "uuid"].iter().enumerate() {
                    let target = format!("{tp}/id/{i}");
                    values.insert(
                        format!("{name}_ref"),
                        self.link(&format!("session.{name}_ref"), target.clone())?,
                    );
                    self.pair(format!("{sp}/{name}"), target);
                }
            }
            (uid, uuid) => {
                if let Some(value) = uid.as_ref().or(uuid.as_ref()) {
                    entity.insert("id".into(), json!(value));
                }
                for (name, present) in [("uid", uid.is_some()), ("uuid", uuid.is_some())] {
                    if present {
                        let target = format!("{tp}/id");
                        values.insert(
                            format!("{name}_ref"),
                            self.link(&format!("session.{name}_ref"), target.clone())?,
                        );
                        self.pair(format!("{sp}/{name}"), target);
                    }
                }
            }
        }
        if let Some(value) = text(source, "uid_alt")? {
            entity.insert("raw".into(), json!({"uid_alt":value}));
            let target = format!("{tp}/raw/uid_alt");
            values.insert(
                "uid_alt_ref".into(),
                self.link("session.uid_alt_ref", target.clone())?,
            );
            self.pair(format!("{sp}/uid_alt"), target);
        }
        if let Some(value) = text(source, "credential_uid")? {
            entity.insert(
                "relationships".into(),
                json!({"depends_on":{"entity":{"id":[value]}}}),
            );
            let target = format!("{tp}/relationships/depends_on/entity/id/0");
            values.insert(
                "credential_uid_ref".into(),
                self.link("session.credential_uid_ref", target.clone())?,
            );
            self.pair(format!("{sp}/credential_uid"), target);
        }
        self.copy(
            source,
            &[
                ("issuer", "issuer"),
                ("terminal", "terminal"),
                ("expiration_reason", "expiration_reason"),
                ("is_mfa", "mfa_used"),
                ("is_remote", "is_remote"),
                ("is_vpn", "is_vpn"),
                ("created_time", "created_time_millis"),
                ("created_time_dt", "created_time_dt"),
                ("expiration_time", "expiration_time_millis"),
                ("expiration_time_dt", "expiration_time_dt"),
            ],
            sp,
            &metadata,
            &mut values,
        )?;
        if let Some(count) = source.get("count") {
            values.insert(
                "identical_count_decimal".into(),
                Value::String(decimal(count)?),
            );
            self.pair(
                format!("{sp}/count"),
                format!("{metadata}/identical_count_decimal"),
            );
        }
        self.entities.push(Value::Object(entity));
        Ok(Value::Object(values))
    }
}
fn require_value(
    native: &ValidationPlan,
    owner: &str,
    member: &str,
    kind: LinkedRecordValue<'_>,
) -> Result<(), Error> {
    if native.linked_record_value(
        owner,
        member,
        &[("session.binding", Some("target_session"))],
        kind,
    ) {
        Ok(())
    } else {
        Err(invalid(format!(
            "connection target domain differs: {member}"
        )))
    }
}
impl Prepared {
    pub fn compile(
        value: &Value,
        reference: &Value,
        class: &str,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        super::source_owned::declaration_budget(value, 0, &mut 4096)?;
        let d: Declaration = serde_json::from_value(value.clone())?;
        let source_path = d.source_path.iter().map(String::as_str).collect::<Vec<_>>();
        let evidence = class == "evidence_info" && source_path == EVIDENCE_PATH;
        let source = match source_path.as_slice() {
            [source] => *source,
            [_, _] if evidence => "query_evidence.connection_info",
            _ => return Err(invalid("exact connection source path required")),
        };
        let scope = ConnectionScope::select(source, &d.network_path, &d.target_collection)
            .ok_or_else(|| invalid("exact connection source and target scope required"))?;
        let endpointless = scope.endpointless_source(class);
        if d.entity_collection != "entity.target"
            || d.target_class
                .as_ref()
                .is_some_and(|v| v.is_empty() || v.len() > 128)
            || d.target_activity
                .as_ref()
                .is_some_and(|v| v.is_empty() || v.len() > 128)
            || d.target_class.is_some() != d.target_activity.is_some()
            || native.selected_event_identity()
                != d.target_class.as_deref().zip(d.target_activity.as_deref())
            || reference["classes"][class]["attributes"]["activity_id"]["enum"]
                .get(d.source_activity.to_string())
                .is_none()
        {
            return Err(invalid(
                "ordinary connection route, bounded target scope and declared source activity required",
            ));
        }
        if scope.is_evidence() {
            let selected = native.sources().next().map(|source| source.id.as_str());
            if !matches!(
                (d.source_activity, selected),
                (1, Some("states/live_evidence_source"))
                    | (0 | 99, Some("records/evidence_info_source_roots"))
            ) {
                return Err(invalid("exact query evidence route required"));
            }
            native.check_reference_binding(
                EVIDENCE_LINK,
                &format!("{EVIDENCE_OWNER}.connection_info_ref"),
                &d.target_collection,
                None,
            )?;
        }
        if let Some(owner) = endpointless {
            let (definition, activity) = owner
                .selection(d.source_activity)
                .ok_or_else(|| invalid("unsupported direct connection activity"))?;
            let attrs = &reference["classes"][class]["attributes"];
            if native.sources().next().map(|source| source.id.as_str()) != Some(definition)
                || d.target_activity.as_deref() != activity
                || attrs["connection_info"]["requirement"] != "required"
                || attrs.get("src_endpoint").is_some()
                || attrs.get("dst_endpoint").is_some()
            {
                return Err(invalid(
                    "direct connection requires exact native selection and source authority",
                ));
            }
        }
        if !SourceObjectSelector::from_reference(reference, class, &source_path)?.is_singleton()
            || !native
                .object_selector(&d.target_collection)?
                .admits_root_array()
            || !native
                .object_selector(&d.entity_collection)?
                .admits_root_array()
            || !native
                .object_selector(&d.network_path)?
                .admits_scalar_path()
        {
            return Err(invalid(
                "singleton source/network and native append pools required",
            ));
        }
        let input = ConnectionInputPlan::compile(reference, class, &source_path)?;
        for member in [
            "boundary_label",
            "direction_label",
            "protocol_version_label",
            "flag_history",
            "tcp_flags_decimal",
            "session.issuer",
            "session.terminal",
            "session.expiration_reason",
            "session.identical_count_decimal",
            "session.created_time_dt",
            "session.expiration_time_dt",
        ] {
            require_value(
                native,
                &d.target_collection,
                member,
                LinkedRecordValue::Text,
            )?;
        }
        for member in ["session.mfa_used", "session.is_remote", "session.is_vpn"] {
            require_value(
                native,
                &d.target_collection,
                member,
                LinkedRecordValue::Boolean,
            )?;
        }
        for member in [
            "tcp_flags",
            "session.created_time_millis",
            "session.expiration_time_millis",
        ] {
            require_value(
                native,
                &d.target_collection,
                member,
                LinkedRecordValue::Integer,
            )?;
        }
        for (table, expected, target) in [
            (
                &d.boundary_values,
                (1..=11).collect::<BTreeSet<_>>(),
                "boundary",
            ),
            (
                &d.direction_values,
                [1, 2, 3].into_iter().collect(),
                "direction",
            ),
            (
                &d.protocol_version_values,
                [4, 6].into_iter().collect(),
                "type",
            ),
        ] {
            if table.keys().copied().collect::<BTreeSet<_>>() != expected
                || table.values().any(|s| s.is_empty() || s.len() > 128)
            {
                return Err(invalid(
                    "finite connection table must cover every supported source code",
                ));
            }
            for value in table.values() {
                let bytes = serde_json::to_vec(value)?;
                let raw = RawDocument::parse(&bytes)?;
                if target == "boundary" {
                    require_value(
                        native,
                        &d.target_collection,
                        target,
                        LinkedRecordValue::Constant(raw.root()),
                    )?;
                } else if !native
                    .admits_projection_scalar(&format!("{}.{target}", d.network_path), raw.root())
                {
                    return Err(invalid(
                        "native network must admit finite connection values",
                    ));
                }
            }
        }
        for field in [
            "boundary_unmapped_code",
            "direction_unmapped_code",
            "protocol_version_unmapped_code",
        ] {
            for token in [b"0".as_slice(), b"99".as_slice()] {
                let raw = RawDocument::parse(token)?;
                require_value(
                    native,
                    &d.target_collection,
                    field,
                    LinkedRecordValue::LongConstant(raw.root()),
                )?;
            }
        }
        let local = RawDocument::parse(b"true")?;
        require_value(
            native,
            &d.target_collection,
            "direction_local",
            LinkedRecordValue::Constant(local.root()),
        )?;
        for role in [scope.connection_role, scope.session_role] {
            let selectors = [("ecspect.context.role", Some(role))];
            if !native.linked_record_value(
                &d.entity_collection,
                "id",
                &selectors,
                LinkedRecordValue::Text,
            ) || role == scope.session_role
                && (!native.linked_record_value(
                    &d.entity_collection,
                    "id",
                    &selectors,
                    LinkedRecordValue::TextArray,
                ) || !native.linked_record_value(
                    &d.entity_collection,
                    "type",
                    &selectors,
                    LinkedRecordValue::TextArray,
                ))
            {
                return Err(invalid("native connection/session identity shape differs"));
            }
        }
        let specs = [
            ("network_ref", d.network_path.clone(), None, false),
            (
                "connection_owner_ref",
                d.entity_collection.clone(),
                None,
                false,
            ),
            (
                "session.session_ref",
                d.entity_collection.clone(),
                None,
                false,
            ),
            (
                "uid_ref",
                format!("{}.id", d.entity_collection),
                Some(ValueType::String),
                false,
            ),
            (
                "session.uid_ref",
                format!("{}.id", d.entity_collection),
                Some(ValueType::String),
                false,
            ),
            (
                "session.uuid_ref",
                format!("{}.id", d.entity_collection),
                Some(ValueType::String),
                false,
            ),
            (
                "session.uid_alt_ref",
                format!("{}.raw.uid_alt", d.entity_collection),
                Some(ValueType::String),
                true,
            ),
            (
                "session.credential_uid_ref",
                format!("{}.relationships.depends_on.entity.id", d.entity_collection),
                Some(ValueType::String),
                true,
            ),
            (
                "direction_ref",
                format!("{}.direction", d.network_path),
                Some(ValueType::String),
                false,
            ),
            (
                "community_uid_ref",
                format!("{}.community_id", d.network_path),
                Some(ValueType::String),
                false,
            ),
            (
                "protocol_name_ref",
                format!("{}.transport", d.network_path),
                Some(ValueType::String),
                false,
            ),
            (
                "protocol_num_ref",
                format!("{}.iana_number", d.network_path),
                Some(ValueType::String),
                false,
            ),
            (
                "protocol_version_ref",
                format!("{}.type", d.network_path),
                Some(ValueType::String),
                false,
            ),
        ];
        if d.bindings.len() != specs.len() + usize::from(scope.is_proxy()) {
            return Err(invalid("complete connection bindings required"));
        }
        for (local, target, kind, alternative) in specs {
            let binding = d
                .bindings
                .get(local)
                .filter(|s| !s.is_empty() && s.len() <= 128)
                .ok_or_else(|| invalid("connection binding missing"))?;
            let source = format!("{}.{local}", d.target_collection);
            if alternative {
                native.check_primitive_reference_alternative(
                    binding,
                    &source,
                    &target,
                    ValueType::String,
                )?;
            } else {
                native.check_reference_binding(binding, &source, &target, kind)?;
            }
        }
        if scope.is_proxy() {
            let binding = d
                .bindings
                .get("proxy_ref")
                .ok_or_else(|| invalid("proxy server reference binding required"))?;
            native.check_reference_binding(
                binding,
                &format!("{}.proxy_ref", d.target_collection),
                "related",
                None,
            )?;
        }
        let tcp = AnchoredRecordInteger {
            source: "tcp_flags".into(),
            target: "tcp_flags".into(),
            nonnegative: false,
            integer_t: false,
            port_t: false,
            enum_codes: Vec::new(),
            decimal: Some(AnchoredIntegerDecimal {
                target: "tcp_flags_decimal".into(),
                max_bytes: 32766,
            }),
        };
        integers::check_target_rules(std::slice::from_ref(&tcp), &d.target_collection, native)?;
        Ok(Self {
            declaration: d,
            proxy_source: scope.has_proxy_source(reference, class),
            scope,
            input,
            evidence,
            endpointless,
            tcp,
        })
    }
    pub fn project(
        &self,
        source: &[u8],
        context: &[u8],
        staged: &str,
        preconditions: &FreshRecordPreconditions,
        native: &ValidationPlan,
    ) -> Result<ConnectionRecordResult, ConnectionRecordFailure> {
        if source.len() > BUDGET || context.len() > BUDGET || staged.len() > BUDGET {
            return Err(Refusal::OutputLimit.into());
        }
        let source_sha256 = hash(source);
        let context_sha256 = hash(context);
        if source_sha256 != preconditions.source_sha256
            || context_sha256 != preconditions.context_sha256
        {
            return Err(Refusal::Association.into());
        }
        let input = RawDocument::parse(source).map_err(|e| failed(Refusal::SourceValue, e))?;
        let selected = self
            .input
            .select(&input)
            .map_err(|e| failed(Refusal::SourceValue, e))?;
        let construct_evidence = self.evidence && !selected.occurrences.is_empty();
        if self.endpointless.is_some() && selected.occurrences.len() != 1 {
            return Err(Refusal::SourceValue.into());
        }
        let source_class = self
            .endpointless
            .map(EndpointlessSource::class)
            .or(construct_evidence.then_some("evidence_info"));
        if input
            .root()
            .get("activity_id")
            .and_then(|v| v.number())
            .and_then(|n| n.as_u64())
            != Some(self.declaration.source_activity)
        {
            return Err(Refusal::SourceHeader.into());
        }
        let original = RawDocument::parse(context).map_err(|e| failed(Refusal::ContextShape, e))?;
        let d = &self.declaration;
        if get(original.root(), "ecspect.class").and_then(|n| n.string())
            != d.target_class.as_deref()
            || get(original.root(), "ecspect.activity").and_then(|n| n.string())
                != d.target_activity.as_deref()
        {
            return Err(Refusal::ContextAction.into());
        }
        if let Some(class) = source_class {
            if get(original.root(), SOURCE_CLASSIFICATION).and_then(RawNode::string) != Some(class)
                || construct_evidence && get(original.root(), EVIDENCE_OWNER).is_some()
                || class == "network_connection_query"
                    && d.source_activity == 1
                    && get(original.root(), "event.action").and_then(RawNode::string)
                        != Some("query")
            {
                return Err(Refusal::SourceContextIdentity.into());
            }
        } else {
            let validation = native.validate(&original);
            if !validation.structure_valid() {
                return Err(failed(
                    Refusal::ContextShape,
                    invalid(format!("{:?}", validation.diagnostics)),
                ));
            }
        }
        let proxy_ref = if self.proxy_source && !selected.occurrences.is_empty() {
            proxy_server_ref(input.root(), original.root())?
        } else {
            None
        };
        let original =
            RawDocument::parse(staged.as_bytes()).map_err(|e| failed(Refusal::ContextShape, e))?;
        if let Some(class) = source_class {
            if get(original.root(), SOURCE_CLASSIFICATION).and_then(RawNode::string) != Some(class)
                || construct_evidence && get(original.root(), EVIDENCE_OWNER).is_some()
            {
                return Err(Refusal::TargetConflict.into());
            }
        } else if staged.as_bytes() != context {
            let validation = native.validate(&original);
            if !validation.structure_valid() {
                return Err(failed(
                    Refusal::ContextShape,
                    invalid(format!("{:?}", validation.diagnostics)),
                ));
            }
        }
        if selected.occurrences.is_empty() {
            let candidate = staged.to_owned();
            return Ok(ConnectionRecordResult {
                candidate_sha256: hash(candidate.as_bytes()),
                candidate,
                source_sha256,
                context_sha256,
                roots: Vec::new(),
                fields: Vec::new(),
                references: Vec::new(),
                absent: selected.absent,
                context_relocations: Vec::new(),
            });
        }
        if selected.occurrences.len() != 1 {
            return Err(Refusal::SourceValue.into());
        }
        let occurrence = selected.occurrences.first().ok_or(Refusal::SourceValue)?;
        if get(original.root(), &d.network_path).is_some_and(|n| n.kind() != Kind::Object) {
            return Err(Refusal::ContextShape.into());
        }
        let (count, wrap) = pool(get(original.root(), &d.entity_collection))?;
        let (observations, wrap_observations) = pool(get(original.root(), &d.target_collection))?;
        if wrap_observations || count > 4093 || observations >= 4096 {
            return Err(Refusal::OutputLimit.into());
        }
        if let Some(reference) = proxy_ref
            && proxy_server_ref(input.root(), original.root())? != Some(reference)
        {
            return Err(Refusal::SourceContextIdentity.into());
        }
        let op = format!("{}/{observations}", pointer(&d.target_collection));
        let sp = &occurrence.pointer;
        let node = occurrence.value;
        if self.endpointless.is_some()
            && get(
                original.root(),
                "ecspect.target.network.direction_unmapped_code",
            )
            .is_some_and(|legacy| {
                legacy.number().and_then(|number| number.as_u64()) != code(node, "direction_id")
            })
        {
            return Err(Refusal::TargetConflict.into());
        }
        let mut draft = Draft {
            declaration: d,
            scope: &self.scope,
            original: original.root(),
            observation: op.clone(),
            fields: Vec::new(),
            references: Vec::new(),
            writes: BTreeMap::new(),
            entities: Vec::new(),
        };
        let mut values = Map::new();
        if let Some(reference) = proxy_ref {
            values.insert(
                "proxy_ref".into(),
                draft.link("proxy_ref", reference.into())?,
            );
        }
        draft.copy(
            node,
            &[
                ("boundary", "boundary_label"),
                ("direction", "direction_label"),
                ("protocol_ver", "protocol_version_label"),
                ("flag_history", "flag_history"),
            ],
            sp,
            &op,
            &mut values,
        )?;
        if let Some(id) = code(node, "boundary_id") {
            let (field, value) = if let Some(value) = d.boundary_values.get(&id) {
                ("boundary", json!(value))
            } else {
                ("boundary_unmapped_code", json!(id))
            };
            values.insert(field.into(), value);
            draft.pair(format!("{sp}/boundary_id"), format!("{op}/{field}"));
        }
        let direction = code(node, "direction_id").ok_or(Refusal::SourceValue)?;
        if let Some(value) = d.direction_values.get(&direction) {
            draft.carrier(
                format!("{sp}/direction_id"),
                "direction",
                value.clone(),
                "direction_ref",
                &mut values,
            )?;
        } else {
            if get(original.root(), &format!("{}.direction", d.network_path)).is_some() {
                return Err(Refusal::TargetConflict.into());
            }
            let (field, value) = if direction == 4 {
                ("direction_local", json!(true))
            } else {
                ("direction_unmapped_code", json!(direction))
            };
            values.insert(field.into(), value);
            draft.pair(format!("{sp}/direction_id"), format!("{op}/{field}"));
        }
        for (from, to, link) in [
            ("community_uid", "community_id", "community_uid_ref"),
            ("protocol_name", "transport", "protocol_name_ref"),
        ] {
            if let Some(value) = text(node, from)? {
                draft.carrier(format!("{sp}/{from}"), to, value, link, &mut values)?;
            }
        }
        if let Some(value) = node.get("protocol_num") {
            draft.carrier(
                format!("{sp}/protocol_num"),
                "iana_number",
                decimal(value)?,
                "protocol_num_ref",
                &mut values,
            )?;
        }
        if let Some(id) = code(node, "protocol_ver_id") {
            if let Some(value) = d.protocol_version_values.get(&id) {
                draft.carrier(
                    format!("{sp}/protocol_ver_id"),
                    "type",
                    value.clone(),
                    "protocol_version_ref",
                    &mut values,
                )?;
            } else {
                if get(original.root(), &format!("{}.type", d.network_path)).is_some() {
                    return Err(Refusal::TargetConflict.into());
                }
                values.insert("protocol_version_unmapped_code".into(), json!(id));
                draft.pair(
                    format!("{sp}/protocol_ver_id"),
                    format!("{op}/protocol_version_unmapped_code"),
                );
            }
        }
        if get(original.root(), &d.network_path).is_some() || !draft.writes.is_empty() {
            values.insert(
                "network_ref".into(),
                draft.link("network_ref", pointer(&d.network_path))?,
            );
        }
        let mut integer_budget = BUDGET;
        integers::build(
            &self.tcp,
            node,
            (sp, &op),
            (&mut values, &mut draft.fields),
            &mut integer_budget,
        )?;
        if let Some(uid) = text(node, "uid")? {
            let owner = format!("{}/{count}", pointer(&d.entity_collection));
            draft
                .entities
                .push(json!({"id":uid,"ecspect":{"context":{"role":self.scope.connection_role}}}));
            values.insert(
                "connection_owner_ref".into(),
                draft.link("connection_owner_ref", owner.clone())?,
            );
            values.insert(
                "uid_ref".into(),
                draft.link("uid_ref", format!("{owner}/id"))?,
            );
            draft.pair(format!("{sp}/uid"), format!("{owner}/id"));
        }
        if let Some(session) = node.get("session") {
            values.insert(
                "session".into(),
                draft.session(
                    session,
                    &format!("{sp}/session"),
                    count + draft.entities.len(),
                )?,
            );
        }
        if construct_evidence {
            let mut owner = json!({
                "child": "connection_info",
                "reported_type_id": EVIDENCE_TYPE,
                "connection_info_ref": op,
            });
            let owner_pointer = pointer(EVIDENCE_OWNER);
            draft.pair(
                "/query_evidence/query_type_id".into(),
                format!("{owner_pointer}/reported_type_id"),
            );
            if let Some(label) =
                get(input.root(), "query_evidence.query_type").and_then(|node| node.string())
            {
                owner["reported_type_label"] = json!(label);
                draft.pair(
                    "/query_evidence/query_type".into(),
                    format!("{owner_pointer}/reported_type_label"),
                );
            }
            draft.references.push(ConnectionReference {
                binding: EVIDENCE_LINK.into(),
                reference: format!("{owner_pointer}/connection_info_ref"),
                target: op.clone(),
            });
            draft.writes.insert(EVIDENCE_OWNER.into(), owner);
        }
        let entity_path = d
            .entity_collection
            .split('.')
            .map(Segment::Key)
            .collect::<Vec<_>>();
        let observation_path = d
            .target_collection
            .split('.')
            .map(Segment::Key)
            .collect::<Vec<_>>();
        let write_paths = draft
            .writes
            .keys()
            .map(|p| p.split('.').map(Segment::Key).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let mut budget = BUDGET;
        let mut encode = |value: &Value| -> Result<String, Refusal> {
            let s = bounded_json(value, budget)?;
            budget = budget.checked_sub(s.len()).ok_or(Refusal::OutputLimit)?;
            Ok(s)
        };
        let writes = draft
            .writes
            .values()
            .map(&mut encode)
            .collect::<Result<Vec<_>, _>>()?;
        let entities = draft
            .entities
            .iter()
            .map(&mut encode)
            .collect::<Result<Vec<_>, _>>()?;
        let observation = encode(&Value::Object(values))?;
        let write_docs = writes
            .iter()
            .map(|s| RawDocument::parse(s.as_bytes()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| failed(Refusal::Representation, e))?;
        let entity_docs = entities
            .iter()
            .map(|s| RawDocument::parse(s.as_bytes()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| failed(Refusal::Representation, e))?;
        let observation_doc = RawDocument::parse(observation.as_bytes())
            .map_err(|e| failed(Refusal::Representation, e))?;
        let edits = write_docs
            .iter()
            .zip(&write_paths)
            .map(|(doc, path)| LocatedEdit {
                value: doc.root(),
                target: path,
            })
            .collect::<Vec<_>>();
        let mut appends = entity_docs
            .iter()
            .map(|doc| LocatedEdit {
                value: doc.root(),
                target: &entity_path,
            })
            .collect::<Vec<_>>();
        appends.push(LocatedEdit {
            value: observation_doc.root(),
            target: &observation_path,
        });
        let wrapping = if wrap && !entity_docs.is_empty() {
            vec![entity_path.as_slice()]
        } else {
            Vec::new()
        };
        let candidate = edit::render_at_and_append_objects_wrapping_scalars(
            original.root(),
            &edits,
            &appends,
            &wrapping,
        )
        .map_err(|e| failed(Refusal::TargetConflict, e))?
        .ok_or(Refusal::OutputLimit)?;
        let document = RawDocument::parse(candidate.as_bytes())
            .map_err(|e| failed(Refusal::OutputLimit, e))?;
        let validation = native.validate(&document);
        if !validation.structure_valid() {
            return Err(failed(
                Refusal::TargetInvalid,
                invalid(format!("{:?}", validation.diagnostics)),
            ));
        }
        for link in &draft.references {
            native
                .verify_constructed_inline_links(
                    &link.binding,
                    &[(&link.reference, &link.target)],
                    &document,
                )
                .map_err(|e| failed(Refusal::TargetInvalid, e))?;
        }
        let context_relocations = if wrapping.is_empty() {
            Vec::new()
        } else {
            vec![RecordPair {
                source: pointer(&d.entity_collection),
                target: format!("{}/0", pointer(&d.entity_collection)),
            }]
        };
        Ok(ConnectionRecordResult {
            candidate_sha256: hash(candidate.as_bytes()),
            candidate,
            source_sha256,
            context_sha256,
            roots: vec![RecordPair {
                source: sp.clone(),
                target: op,
            }],
            fields: draft.fields,
            references: draft.references,
            absent: selected.absent,
            context_relocations,
        })
    }
}
impl<'a> ConnectionRecordPlan<'a> {
    pub fn compile(
        value: &Value,
        reference: &Value,
        class: &str,
        native: &'a ValidationPlan,
    ) -> Result<Self, Error> {
        Ok(Self {
            prepared: Prepared::compile(value, reference, class, native)?,
            native,
        })
    }
    pub fn project(
        &self,
        source: &[u8],
        context: &[u8],
        preconditions: &FreshRecordPreconditions,
    ) -> Result<ConnectionRecordResult, ConnectionRecordFailure> {
        let staged = std::str::from_utf8(context).map_err(|_| Refusal::ContextShape)?;
        self.prepared
            .project(source, context, staged, preconditions, self.native)
    }
}
#[cfg(test)]
#[path = "connection_records_cases.rs"]
mod cases;
#[cfg(test)]
#[path = "connection_records_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "connection_records_boundary_cases.rs"]
mod boundary_cases;
