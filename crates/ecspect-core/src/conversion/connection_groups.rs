//! Registry adapter for the complete, atomic ordinary connection constructor.
use super::anchored_records::RecordPair;
use super::{
    ConnectionRecordFailure, ConnectionReference, Error, FreshRecordPreconditions,
    IdentityComparison, Refusal, Route, connection_records, connection_scope::ConnectionScope,
    contract, invalid,
};
use crate::{
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectionRecordGroup {
    pub id: String,
    pub meaning: String,
    pub records: Value,
}

#[derive(Debug, Serialize)]
pub struct ConnectionRecordGroupResult {
    pub id: String,
    pub roots: Vec<RecordPair>,
    pub fields: Vec<RecordPair>,
    pub references: Vec<ConnectionReference>,
    pub absent: Vec<String>,
    pub context_relocations: Vec<RecordPair>,
}

impl ConnectionRecordGroup {
    pub(crate) fn scope(&self) -> Result<ConnectionScope, Error> {
        let select = || {
            let source = self.records["source_path"].as_array()?;
            let field = match source.as_slice() {
                [field] if !field.as_str()?.contains('.') => field.as_str()?,
                [parent, field] if parent == "query_evidence" && field == "connection_info" => {
                    "query_evidence.connection_info"
                }
                _ => return None,
            };
            ConnectionScope::select(
                field,
                self.records["network_path"].as_str()?,
                self.records["target_collection"].as_str()?,
            )
        };
        select().ok_or_else(|| invalid("exact connection source and target scope required"))
    }

    pub(crate) fn check(&self) -> Result<usize, Error> {
        let scope = self.scope()?;
        if !contract::name(&self.id)
            || self.meaning.trim().is_empty()
            || self.meaning.len() > 4096
            || self.meaning.chars().any(char::is_control)
            || self.records["entity_collection"] != "entity.target"
            || ["source_activity", "target_class", "target_activity"]
                .iter()
                .any(|key| self.records.get(key).is_some())
        {
            return Err(invalid(
                "bounded ordinary connection group without duplicated route metadata required",
            ));
        }
        Ok(13 + usize::from(scope.is_evidence()))
    }
    pub(crate) fn owned_paths(&self) -> Result<Vec<String>, Error> {
        let scope = self.scope()?;
        let carriers = [
            "direction",
            "community_id",
            "transport",
            "iana_number",
            "type",
        ];
        let mut owned: Vec<String> = ["entity.target".into(), scope.observation.into()]
            .into_iter()
            .chain(carriers.map(|leaf| format!("{}.{leaf}", scope.network)))
            .collect();
        if scope.is_evidence() {
            owned.push(super::connection_scope::EVIDENCE_OWNER.into());
        }
        Ok(owned)
    }
    /// Every provided peer witness must agree; omitting a witness from authored
    /// configuration must not allow a contradictory observed endpoint through.
    pub(crate) fn check_routes(&self, class: &str, routes: &[Route]) -> Result<(), Error> {
        let scope = self.scope()?;
        if scope.is_evidence() {
            if class == "evidence_info"
                && matches!(routes, [query, unclassified]
                    if query.source_activities == [1]
                    && query.context_action.as_deref() == Some("query")
                    && query.source_identities.is_empty()
                    && matches!(&query.target, Selection::State { definition }
                        if definition == "states/live_evidence_source")
                    && unclassified.source_activities == [0, 99]
                    && unclassified.context_action.is_none()
                    && unclassified.source_identities.is_empty()
                    && matches!(&unclassified.target, Selection::Record { definition }
                        if definition == "records/evidence_info_source_roots"))
            {
                return Ok(());
            }
            return Err(invalid(
                "exact Query and unclassified evidence routes required",
            ));
        }
        if scope.is_proxy() {
            if routes
                .iter()
                .any(|route| !route.source_identities.is_empty())
            {
                return Err(invalid("proxy connection requires its own server evidence"));
            }
            return Ok(());
        }
        if let Some(source) = scope.endpointless_source(class) {
            for route in routes {
                if !route.source_identities.is_empty()
                    || route.source_activities.iter().any(|activity| {
                        let Some((definition, action)) = source.selection(*activity) else {
                            return true;
                        };
                        match &route.target {
                            Selection::State { definition: target } => {
                                *activity != 1
                                    || class != "network_connection_query"
                                    || target != definition
                                    || route.context_action.as_deref() != Some("query")
                            }
                            Selection::Event {
                                definition: target,
                                activity: target_action,
                                profiles,
                            } => {
                                target != definition
                                    || action != Some(target_action.as_str())
                                    || !profiles.is_empty()
                            }
                            Selection::Record { definition: target } => {
                                !matches!(activity, 0 | 99) || target != definition
                            }
                        }
                    })
                {
                    return Err(invalid(
                        "direct connection requires its declared source activity and native selection",
                    ));
                }
            }
            return Ok(());
        }
        for route in routes {
            for (source, target) in [("src_endpoint", "source"), ("dst_endpoint", "destination")] {
                let identity = route
                    .source_identities
                    .iter()
                    .find(|identity| {
                        identity.source_path == [source] && identity.target_owner == target
                    })
                    .ok_or_else(|| {
                        invalid("connection route requires both original endpoint identities")
                    })?;
                if identity.source_object != "network_endpoint"
                    || identity.when_present != ["connection_info"]
                    || identity.witnesses.len() != 3
                {
                    return Err(invalid("connection endpoint identity scope differs"));
                }
                for (source, target, anchor, kind) in [
                    ("ip", "ip", true, IdentityComparison::Ip),
                    ("hostname", "domain", true, IdentityComparison::Text),
                    ("port", "port", false, IdentityComparison::Port),
                ] {
                    if !identity.witnesses.iter().any(|w| {
                        w.source_field == source
                            && w.target_field == target
                            && w.anchor == anchor
                            && matches!(
                                (w.comparison, kind),
                                (IdentityComparison::Ip, IdentityComparison::Ip)
                                    | (IdentityComparison::Text, IdentityComparison::Text)
                                    | (IdentityComparison::Port, IdentityComparison::Port)
                            )
                    }) {
                        return Err(invalid(
                            "connection endpoint requires the IP, hostname and port witness semantics",
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}

pub(super) fn optional_group<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<ConnectionRecordGroup>, D::Error> {
    ConnectionRecordGroup::deserialize(d).map(Some)
}

pub(super) fn descriptions(
    group: Option<&ConnectionRecordGroup>,
    reference: &Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    let mut output = BTreeMap::new();
    if let Some(group) = group {
        group.check()?;
        let scope = group.scope()?;
        let source = scope.source;
        let session = format!("{source}.session");
        for (prefix, object) in [
            (source, "network_connection_info"),
            (session.as_str(), "session"),
        ] {
            let attrs = reference["objects"][object]["attributes"]
                .as_object()
                .ok_or_else(|| invalid("connection source descriptions missing"))?;
            for (field, attr) in attrs {
                let description = attr["description"]
                    .as_str()
                    .or_else(|| attr["caption"].as_str())
                    .ok_or_else(|| invalid("connection source field has no definition"))?;
                output.insert(format!("{prefix}.{field}"), description.to_owned());
            }
        }
        let root = if scope.is_evidence() {
            let owner = &reference["classes"][class]["attributes"]["query_evidence"];
            let meaning = owner["description"]
                .as_str()
                .ok_or_else(|| invalid("query evidence owner meaning missing"))?;
            output.insert("query_evidence".into(), meaning.into());
            let attrs = &reference["objects"]["query_evidence"]["attributes"];
            for field in ["query_type_id", "query_type"] {
                let description = attrs[field]["description"]
                    .as_str()
                    .ok_or_else(|| invalid("query evidence classification meaning missing"))?;
                output.insert(format!("query_evidence.{field}"), description.to_owned());
            }
            &attrs["connection_info"]
        } else {
            &reference["classes"][class]["attributes"][source]
        };
        if let Some(description) = root["description"]
            .as_str()
            .or_else(|| root["caption"].as_str())
        {
            output.insert(source.into(), description.into());
        }
    }
    Ok(output)
}

pub(super) struct Prepared {
    routes: Vec<BTreeMap<u64, connection_records::Prepared>>,
}
impl Prepared {
    pub(super) fn compile(
        group: &ConnectionRecordGroup,
        reference: &Value,
        class: &str,
        routes: &[Route],
        native: &[ValidationPlan],
    ) -> Result<Self, Error> {
        group.check()?;
        group.check_routes(class, routes)?;
        if routes.len() != native.len() {
            return Err(invalid("connection route plans differ"));
        }
        let mut prepared = Vec::new();
        for (route, plan) in routes.iter().zip(native) {
            let mut activities = BTreeMap::new();
            for activity in &route.source_activities {
                let mut declaration = group.records.clone();
                declaration["source_activity"] = json!(activity);
                let scope = plan.selected_event_identity();
                declaration["target_class"] = json!(scope.map(|p| p.0));
                declaration["target_activity"] = json!(scope.map(|p| p.1));
                activities.insert(
                    *activity,
                    connection_records::Prepared::compile(&declaration, reference, class, plan)?,
                );
            }
            prepared.push(activities);
        }
        Ok(Self { routes: prepared })
    }
    pub(super) fn project(
        &self,
        group: &ConnectionRecordGroup,
        route: (usize, &ValidationPlan),
        original: (&[u8], &[u8]),
        staged: &str,
        preconditions: &FreshRecordPreconditions,
    ) -> Result<(String, ConnectionRecordGroupResult), ConnectionRecordFailure> {
        let source = RawDocument::parse(original.0).map_err(|cause| ConnectionRecordFailure {
            reason: Refusal::SourceValue,
            cause: Some(cause),
        })?;
        let activity = source
            .root()
            .get("activity_id")
            .and_then(|n| n.number())
            .and_then(|n| n.as_u64())
            .ok_or(Refusal::SourceHeader)?;
        let plan = self
            .routes
            .get(route.0)
            .and_then(|r| r.get(&activity))
            .ok_or(Refusal::SourceHeader)?;
        let result = plan.project(original.0, original.1, staged, preconditions, route.1)?;
        Ok((
            result.candidate,
            ConnectionRecordGroupResult {
                id: group.id.clone(),
                roots: result.roots,
                fields: result.fields,
                references: result.references,
                absent: result.absent,
                context_relocations: result.context_relocations,
            },
        ))
    }
}

/// Keep the typed cause in the public report; JSON emits its diagnostic text.
pub(super) fn serialize_error<S: Serializer>(
    value: &Option<Error>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(error) => serializer.serialize_some(&error.to_string()),
        None => serializer.serialize_none(),
    }
}
