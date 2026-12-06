//! Registry adapter for the shared guarded fresh-root transaction.
use super::anchored_records::{fresh, malware, osint_malware};
use super::finding_anomaly_analysis_transaction as analysis;
use super::finding_attack_graph_registry as finding_graph;
use super::iam_privilege_transaction as iam;
use super::reported_analytic_sensor_transaction as sensors;
use super::reported_cis_benchmark_transaction as benchmarks;
use super::reported_dhcp_relay_transaction as dhcp_relay;
use super::reported_tunnel_interface_ports as tunnel_ports;
use super::reported_windows_service_transaction as windows_services;
use super::startup_item_projection as startup;
use super::*;
use serde::Deserialize;
use serde_json::Value;
mod attestations;
#[path = "reported_smb_dce_rpc_transaction.rs"]
mod smb_dce_rpc;
use super::reported_proxy_constructor;
pub(crate) mod config_state_device_registry;
pub(crate) mod patch_state_device_os_registry;
pub(crate) mod proactive_scan;
pub(crate) mod reported_http_responses;
pub(crate) mod reported_proxy_http_request;
pub(crate) mod reporting_metadata;
mod syslog_facility;
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FreshRecordGroup {
    pub id: String,
    pub meaning: String,
    pub records: Value,
}
#[derive(Debug, Serialize)]
pub struct FreshRecordGroupResult {
    pub id: String,
    pub roots: Vec<anchored_records::RecordPair>,
    pub fields: Vec<anchored_records::RecordPair>,
    pub references: Vec<anchored_records::RecordPair>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub source_advisories: Vec<SourceAdvisory>,
    /// Candidate-only moves of original context objects, without rewriting references.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub context_relocations: Vec<anchored_records::RecordPair>,
    pub unconverted_source_paths: Vec<String>,
    pub absent: Vec<String>,
    pub empty_collections: Vec<String>,
}
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum IndicatorOwner {
    #[default]
    Inventory,
    Matched,
}

impl IndicatorOwner {
    pub(crate) fn selector(self) -> &'static str {
        match self {
            Self::Inventory => "threat.indicator",
            Self::Matched => "threat.enrichments.indicator",
        }
    }

    pub(crate) fn link(self) -> &'static str {
        match self {
            Self::Inventory => "ecspect.target.indicator_malware_link",
            Self::Matched => "ecspect.target.matched_indicator_malware_link",
        }
    }
}

impl FreshRecordGroup {
    pub(crate) fn reported_analytic_sensor(&self) -> Result<Option<&Value>, Error> {
        sensors::contract(self)
    }
    pub(crate) fn smb_dce_rpc(&self) -> Result<Option<&Value>, Error> {
        smb_dce_rpc::contract(self)
    }
    pub(crate) fn reported_finding_product_source(&self) -> Result<Option<&'static str>, Error> {
        let Some(value) = self.records.get("reported_finding_product") else {
            return Ok(None);
        };
        if self.id != "reported_finding_product"
            || self
                .records
                .as_object()
                .is_none_or(|fields| fields.len() != 1)
        {
            return Err(invalid(
                "Reported Finding product requires a distinct construction group",
            ));
        }
        if value == true {
            Ok(Some("finding_info"))
        } else if value == "finding" {
            Ok(Some("finding"))
        } else {
            Err(invalid("Unexpected reported Finding product source owner"))
        }
    }

    pub(crate) fn config_state_device(
        &self,
    ) -> Result<Option<config_state_device_registry::Declaration>, Error> {
        let Some(value) = self
            .records
            .get(config_state_device_registry::DECLARATION_KEY)
        else {
            return Ok(None);
        };
        if self
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        {
            return Err(invalid(
                "reported Config State Device must own its construction group",
            ));
        }
        config_state_device_registry::Declaration::from_value(value).map(Some)
    }

    pub(crate) fn http_response_roles(
        &self,
    ) -> Result<Option<Vec<reported_http_responses::Role>>, Error> {
        let Some(value) = self.records.get("reported_http_responses") else {
            return Ok(None);
        };
        if self
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        {
            return Err(invalid("HTTP responses must own their construction group"));
        }
        Ok(Some(reported_http_responses::roles(value)?))
    }

    pub(crate) fn reported_http_request(
        &self,
    ) -> Result<Option<reported_proxy_http_request::Placement>, Error> {
        use reported_proxy_http_request::Placement;
        for role in [Placement::Event, Placement::Proxy] {
            if let Some(value) = self.records.get(role.declaration()) {
                if value != true
                    || self
                        .records
                        .as_object()
                        .is_none_or(|fields| fields.len() != 1)
                {
                    return Err(invalid(
                        "HTTP request must own a distinct construction group",
                    ));
                }
                return Ok(Some(role));
            }
        }
        Ok(None)
    }

    pub(crate) fn scan_placement(&self) -> Result<Option<proactive_scan::Placement>, Error> {
        for (key, placement) in [
            ("proactive_scan", proactive_scan::Placement::Primary),
            ("remediation_scan", proactive_scan::Placement::Remediation),
        ] {
            if let Some(value) = self.records.get(key) {
                if value != true
                    || self
                        .records
                        .as_object()
                        .is_none_or(|fields| fields.len() != 1)
                {
                    return Err(invalid("invalid proactive scan construction declaration"));
                }
                return Ok(Some(placement));
            }
        }
        Ok(None)
    }

    pub(crate) fn is_reporting_metadata(&self) -> Result<bool, Error> {
        let Some(value) = self.records.get("reporting_metadata") else {
            return Ok(false);
        };
        if (value != true && !self.original_syslog_facility())
            || self
                .records
                .as_object()
                .is_none_or(|fields| fields.len() != 1)
        {
            return Err(invalid(
                "invalid reporting metadata construction declaration",
            ));
        }
        Ok(true)
    }
    pub(crate) fn original_syslog_facility(&self) -> bool {
        self.records
            .get("reporting_metadata")
            .and_then(Value::as_str)
            == Some("with_original_syslog_facility")
    }
    pub(crate) fn joint_roots(&self) -> Result<Option<&[Value]>, Error> {
        let Some(value) = self.records.get("append") else {
            if self.records.get("joint_references").is_some()
                || self.records.get("independent_references").is_some()
            {
                return Err(invalid("joint references require joint roots"));
            }
            return Ok(None);
        };
        let roots = value
            .as_array()
            .filter(|roots| (2..=4).contains(&roots.len()))
            .ok_or_else(|| invalid("joint fresh construction requires two to four roots"))?;
        if self.joint_references() && self.independent_references() {
            return Err(invalid(
                "fresh roots must select one reference transaction mode",
            ));
        }
        let expected_fields = if self.joint_references() || self.independent_references() {
            2
        } else {
            1
        };
        if self
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != expected_fields)
        {
            return Err(invalid("joint fresh construction must own its declaration"));
        }
        if self.joint_references() {
            let owner_path = |root: &Value| {
                root["root_reference"]["field"]
                    .as_str()
                    .and_then(|field| field.rsplit_once('.').map(|(owner, _)| owner.to_owned()))
            };
            let owner = owner_path(&roots[0]);
            if owner.is_none() || roots.iter().any(|root| owner_path(root) != owner) {
                return Err(invalid(
                    "joint references must target fields of one native record",
                ));
            }
        }
        Ok(Some(roots.as_slice()))
    }

    pub(crate) fn joint_references(&self) -> bool {
        self.records.get("joint_references") == Some(&Value::Bool(true))
    }

    fn independent_references(&self) -> bool {
        self.records["independent_references"] == true
    }

    fn joint_paths(&self, roots: &[Value]) -> Result<(Vec<String>, Vec<String>, usize), Error> {
        let first = roots
            .first()
            .ok_or_else(|| invalid("missing joint fresh roots"))?;
        let pool = first["target_collection"]
            .as_str()
            .ok_or_else(|| invalid("joint fresh collection missing"))?;

        let separate_scalars = !self.joint_references()
            && !self.independent_references()
            && roots.iter().all(|root| root["target_shape"] == "scalar")
            && roots.iter().any(|root| root["target_collection"] != pool);

        let mut sources = Vec::<String>::new();
        let mut targets = Vec::<String>::new();
        let mut tags = std::collections::BTreeSet::new();
        let mut links = 0usize;
        for root in roots {
            if !separate_scalars && root["target_collection"] != pool {
                return Err(invalid("joint fresh roots require one native collection"));
            }
            if self.independent_references() {
                if root["root_reference"].is_null() == root["root_reference_list"].is_null() {
                    return Err(invalid(
                        "independent fresh roots each require exactly one native reference",
                    ));
                }
            } else if !separate_scalars {
                let (field, value): (String, String) =
                    serde_json::from_value(root["scope"].clone())?;
                if Some(field.as_str()) != first["scope"][0].as_str() || !tags.insert(value) {
                    return Err(invalid("joint fresh roots require distinct native roles"));
                }
            }
            let (source, owned, count) = fresh::paths(root)?;
            if sources
                .iter()
                .any(|path| super::record_groups::overlaps(path, &source))
            {
                return Err(invalid("joint fresh roots overlap a source path"));
            }
            for target in owned
                .into_iter()
                .filter(|path| separate_scalars || path != pool)
            {
                if targets
                    .iter()
                    .any(|path| super::record_groups::overlaps(path, &target))
                {
                    return Err(invalid("joint fresh roots overlap a native writer"));
                }
                targets.push(target);
            }
            sources.push(source);
            links = links.saturating_add(count);
        }
        if !separate_scalars {
            targets.push(pool.into());
        }
        Ok((sources, targets, links))
    }

    pub(crate) fn identity_csv_placements(
        &self,
        target: &str,
    ) -> Result<Vec<(String, String, Value)>, Error> {
        self.records.get("identity_layout").map_or_else(
            || Ok(Vec::new()),
            |layout| fresh::csv_placements(layout, target),
        )
    }

    pub(crate) fn paths(&self) -> Result<(Vec<String>, Vec<String>), Error> {
        if dhcp_relay::tunnel_contract(self)?.is_some() {
            return Ok((
                vec!["tunnel_interface".into()],
                vec![
                    "event.ecspect.tunnel.interface_ref".into(),
                    dhcp_relay::INTERFACE.into(),
                    "related.ip".into(),
                    "related.hosts".into(),
                ],
            ));
        }
        if windows_services::declared(self)? {
            return Ok((
                windows_services::SOURCES
                    .into_iter()
                    .map(String::from)
                    .collect(),
                windows_services::TARGETS
                    .into_iter()
                    .map(String::from)
                    .collect(),
            ));
        }
        if iam::declared(self)?.is_some() {
            return Ok(iam::paths(self));
        }
        if sensors::contract(self)?.is_some() {
            return Ok((
                vec![sensors::SOURCE.into()],
                vec![sensors::REFERENCES.into(), sensors::POOL.into()],
            ));
        }
        if benchmarks::declared(self)? {
            return Ok((
                vec![benchmarks::SOURCE.into()],
                benchmarks::TARGETS.into_iter().map(String::from).collect(),
            ));
        }
        if smb_dce_rpc::contract(self)?.is_some() {
            return Ok((
                vec![smb_dce_rpc::SOURCE.into()],
                vec![smb_dce_rpc::TARGET.into()],
            ));
        }
        if dhcp_relay::contract(self)?.is_some() {
            return Ok((
                vec![dhcp_relay::SOURCE.into()],
                vec![
                    dhcp_relay::TARGET.into(),
                    dhcp_relay::INTERFACE.into(),
                    "related.ip".into(),
                    "related.hosts".into(),
                ],
            ));
        }
        if tunnel_ports::contract(self)?.is_some() {
            return Ok((
                vec![tunnel_ports::SOURCE.into()],
                vec![tunnel_ports::INLINE.into(), tunnel_ports::LINKED.into()],
            ));
        }
        if startup::declared(self)?.is_some() {
            return Ok((
                vec![startup::SOURCE.into()],
                startup::TARGETS.into_iter().map(String::from).collect(),
            ));
        }
        if analysis::contract(self)?.is_some() {
            return Ok((vec![analysis::SOURCE.into()], vec![analysis::TARGET.into()]));
        }
        if finding_graph::contract(self)?.is_some() {
            return Ok((
                vec![finding_graph::SOURCE.into()],
                vec![finding_graph::TARGET.into()],
            ));
        }
        if let Some(owner) = self.reported_finding_product_source()? {
            use super::finding_reported_product_projection::{LINK, POOL};
            return Ok((
                vec![format!("{owner}.product"), format!("{owner}.product_uid")],
                vec![LINK.into(), POOL.into()],
            ));
        }
        if patch_state_device_os_registry::declaration(self)?.is_some() {
            use patch_state_device_os_registry::{OBSERVATION, SOURCE_OS};
            return Ok((
                vec![SOURCE_OS.into()],
                ["host.os", "host.target.os", OBSERVATION]
                    .map(String::from)
                    .to_vec(),
            ));
        }
        if self.config_state_device()?.is_some() {
            return Ok((
                vec![config_state_device_registry::SOURCE.into()],
                config_state_device_registry::target_paths(),
            ));
        }
        if let Some(roles) = self.http_response_roles()? {
            let sources = roles.iter().map(|role| role.source().into()).collect();
            let targets = [
                "http",
                reported_http_responses::OBSERVATIONS,
                reported_http_responses::HEADERS,
            ]
            .into_iter()
            .chain(roles.iter().map(|role| role.root_reference()))
            .map(str::to_owned)
            .collect();
            return Ok((sources, targets));
        }
        if reported_proxy_constructor::recognizes(self)? {
            return Ok((
                vec![reported_proxy_constructor::SOURCE.into()],
                reported_proxy_constructor::TARGETS
                    .iter()
                    .map(|path| (*path).into())
                    .collect(),
            ));
        }
        if let Some(role) = self.reported_http_request()? {
            let targets = reported_proxy_http_request::POOLS
                .into_iter()
                .chain([role.target()])
                .map(str::to_owned)
                .collect();
            return Ok((vec![role.source().into()], targets));
        }
        if let Some(placement) = self.scan_placement()? {
            return Ok((
                vec![proactive_scan::ROOT.into()],
                [placement.owner(), proactive_scan::TRIGGER]
                    .into_iter()
                    .chain(
                        (placement == proactive_scan::Placement::Primary)
                            .then_some(proactive_scan::CLASSIFICATION),
                    )
                    .map(str::to_owned)
                    .collect(),
            ));
        }
        if let Some(roots) = self.joint_roots()? {
            let (sources, targets, _) = self.joint_paths(roots)?;
            return Ok((sources, targets));
        }
        if let Some(owner) = self.osint_indicator_owner()? {
            return Ok((
                vec![osint_malware::SOURCE.into()],
                vec![malware::TARGET.into(), owner.link().into()],
            ));
        }
        if self.malware()?.is_some() {
            return Ok((vec![malware::SOURCE.into()], vec![malware::TARGET.into()]));
        }
        if self.attestations()?.is_some() {
            return Ok((
                vec![attestations::SOURCE.into()],
                [attestations::TARGET, attestations::HASHES]
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
            ));
        }
        if self.is_reporting_metadata()? {
            return Ok((
                vec![reporting_metadata::ROOT.into()],
                reporting_metadata::TARGET_OWNERS
                    .into_iter()
                    .chain(
                        self.original_syslog_facility()
                            .then_some("log.syslog.facility"),
                    )
                    .map(str::to_owned)
                    .collect(),
            ));
        }
        let (source, targets, _) = fresh::paths(&self.records)?;
        Ok((vec![source], targets))
    }
    pub(crate) fn check(&self) -> Result<usize, Error> {
        if !contract::name(&self.id)
            || self.meaning.trim().is_empty()
            || self.meaning.len() > 4096
            || self.meaning.chars().any(char::is_control)
        {
            return Err(invalid(
                "fresh record group requires a bounded identity and meaning",
            ));
        }
        if dhcp_relay::tunnel_contract(self)?.is_some() || dhcp_relay::contract(self)?.is_some() {
            return Ok(1);
        }
        if tunnel_ports::contract(self)?.is_some() {
            return Ok(1);
        }
        if startup::declared(self)?.is_some() {
            return Ok(1);
        }
        if analysis::contract(self)?.is_some() {
            return Ok(1);
        }
        if finding_graph::contract(self)?.is_some() {
            return Ok(1);
        }
        if self.reported_finding_product_source()?.is_some() {
            return Ok(1);
        }
        if smb_dce_rpc::contract(self)?.is_some() {
            return Ok(0);
        }
        if benchmarks::declared(self)? {
            return Ok(1);
        }
        if sensors::contract(self)?.is_some() {
            return Ok(1);
        }
        if iam::declared(self)?.is_some() {
            return Ok(1);
        }
        if windows_services::declared(self)? {
            return Ok(1);
        }
        if patch_state_device_os_registry::declaration(self)?.is_some() {
            return Ok(1);
        }
        if self.config_state_device()?.is_some() {
            return Ok(2);
        }
        if reported_proxy_constructor::recognizes(self)? {
            return Ok(2);
        }
        if self.reported_http_request()?.is_some() {
            return Ok(1);
        }
        if self.osint_malware()?.is_some() {
            return Ok(1);
        }
        if self.malware()?.is_some() {
            return Ok(0);
        }
        if self.attestations()?.is_some() {
            return Ok(2);
        }
        if let Some(roles) = self.http_response_roles()? {
            return Ok(roles.len());
        }
        if self.is_reporting_metadata()? || self.scan_placement()?.is_some() {
            return Ok(0);
        }
        let (_, _, linked_count) = match self.joint_roots()? {
            Some(roots) => return Ok(self.joint_paths(roots)?.2),
            None => fresh::paths(&self.records)?,
        };
        Ok(linked_count)
    }

    pub(super) fn association_id(&self) -> Option<&String> {
        let Value::String(id) = self.records.get("osint_malware")?.get("association_id")? else {
            return None;
        };
        Some(id)
    }

    pub(crate) fn osint_indicator_owner(&self) -> Result<Option<IndicatorOwner>, Error> {
        Ok(self.osint_malware()?.map(|spec| spec.target_owner))
    }

    fn osint_malware(&self) -> Result<Option<osint_malware::Declaration>, Error> {
        let Some(value) = self.records.get("osint_malware") else {
            return Ok(None);
        };
        if self
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
            || self.association_id().is_none_or(|id| !contract::name(id))
        {
            return Err(invalid(
                "OSINT malware must own its group and bounded association",
            ));
        }
        Ok(Some(serde_json::from_value(value.clone())?))
    }

    fn malware(&self) -> Result<Option<malware::Declaration>, Error> {
        let Some(value) = self.records.get("malware_observations") else {
            return Ok(None);
        };
        if self
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        {
            return Err(invalid(
                "malware observations must own their construction group",
            ));
        }
        Ok(Some(serde_json::from_value(value.clone())?))
    }

    fn attestations(&self) -> Result<Option<attestations::Declaration>, Error> {
        let Some(value) = self.records.get("attestation_evidence") else {
            return Ok(None);
        };
        if self
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        {
            return Err(invalid(
                "attestation evidence must own its construction group",
            ));
        }
        Ok(Some(serde_json::from_value(value.clone())?))
    }
}
pub(crate) fn descriptions(
    group: Option<&FreshRecordGroup>,
    reference: &Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    match group {
        Some(group) => {
            group.check()?;
            if let Some(declaration) = dhcp_relay::tunnel_contract(group)? {
                return dhcp_relay::tunnel_descriptions(declaration, reference);
            }
            if startup::declared(group)?.is_some() {
                return startup::descriptions(reference);
            }
            if windows_services::declared(group)? {
                return windows_services::descriptions(reference);
            }
            if iam::declared(group)?.is_some() {
                return crate::crosswalk::iam_privilege_descriptions(group, reference);
            }
            if let Some(declaration) = group.reported_analytic_sensor()? {
                return crate::crosswalk::analytic_sensor_correspondences::descriptions(
                    declaration,
                    reference,
                );
            }
            if benchmarks::declared(group)? {
                return benchmarks::descriptions(reference);
            }
            if let Some(declaration) = group.smb_dce_rpc()? {
                return crate::crosswalk::smb_dce_rpc_correspondences::descriptions(
                    declaration,
                    reference,
                );
            }
            if let Some(declaration) = dhcp_relay::contract(group)? {
                return dhcp_relay::descriptions(declaration, reference);
            }
            if let Some(declaration) = tunnel_ports::contract(group)? {
                return tunnel_ports::descriptions(declaration, reference);
            }
            if let Some(declaration) = analysis::contract(group)? {
                return analysis::descriptions(declaration, reference);
            }
            if let Some(graph) = finding_graph::contract(group)? {
                return finding_graph::descriptions(graph, reference);
            }
            if let Some(owner) = group.reported_finding_product_source()? {
                let attributes = &reference["objects"][owner]["attributes"];
                let names: &[&str] = if owner == "finding" {
                    &["product", "product_uid"]
                } else {
                    &["product_uid"]
                };
                return names
                    .iter()
                    .map(|name| {
                        let meaning = attributes[*name]["description"]
                            .as_str()
                            .filter(|value| !value.trim().is_empty())
                            .ok_or_else(|| invalid("Missing pinned Finding product description"))?;
                        Ok((format!("{owner}.{name}"), meaning.to_owned()))
                    })
                    .collect();
            }
            if patch_state_device_os_registry::declaration(group)?.is_some() {
                return patch_state_device_os_registry::descriptions(reference, class);
            }
            if let Some(device) = group.config_state_device()? {
                return config_state_device_registry::descriptions(
                    reference,
                    class,
                    device.hardware.as_ref(),
                );
            }
            if let Some(roles) = group.http_response_roles()? {
                return reported_http_responses::descriptions(&roles, reference, class);
            }
            if reported_proxy_constructor::recognizes(group)? {
                return reported_proxy_constructor::descriptions(reference, class);
            }
            if let Some(role) = group.reported_http_request()? {
                return reported_proxy_http_request::descriptions(reference, class, role);
            }
            if group.osint_malware()?.is_some() {
                return osint_malware::descriptions(reference, class);
            }
            if group.malware()?.is_some() {
                return malware::descriptions(reference, class);
            }
            if group.attestations()?.is_some() {
                return attestations::descriptions(reference, class);
            }
            if group.is_reporting_metadata()? {
                return reporting_metadata::descriptions(
                    reference,
                    class,
                    group.original_syslog_facility(),
                );
            }
            if group.scan_placement()?.is_some() {
                return proactive_scan::descriptions(reference, class);
            }
            let mut descriptions = BTreeMap::new();
            for root in group
                .joint_roots()?
                .unwrap_or(std::slice::from_ref(&group.records))
            {
                descriptions.extend(fresh::descriptions(root, reference, class)?);
            }
            Ok(descriptions)
        }
        None => Ok(BTreeMap::new()),
    }
}
pub(super) enum Prepared {
    WindowsServiceNames(windows_services::Prepared),
    IamPrivilege(Box<iam::Prepared>),
    StartupItem(Box<startup::Prepared>),
    AnalyticSensors(sensors::Prepared),
    CisBenchmark(benchmarks::Prepared),
    SmbDceRpc(smb_dce_rpc::Prepared),
    ReportedFindingAnomalyAnalysis(Box<analysis::Prepared>),
    ReportedFindingAttackGraph(Box<super::finding_attack_graph_projection::Prepared>),
    ReportedFindingProduct(Box<super::finding_reported_product_projection::Prepared>),
    Append(Vec<Vec<fresh::Prepared>>),
    DhcpRelay(dhcp_relay::Prepared),
    TunnelPorts(tunnel_ports::Prepared),
    ReportedProxy(Box<reported_proxy_constructor::Prepared>),
    ReportedProxyHttpRequest(Box<reported_proxy_http_request::Prepared>),
    ReportingMetadata(reporting_metadata::Prepared),
    ConfigStateDevice(config_state_device_registry::Prepared),
    PatchStateDeviceOs(Box<patch_state_device_os_registry::Prepared>),
    HttpResponses(Box<reported_http_responses::Prepared>),
    ProactiveScan(Box<proactive_scan::Prepared>),
    Attestation(Box<attestations::Prepared>),
    Malware(Box<malware::Prepared>),
    OsintMalware(Box<osint_malware::Prepared>),
}
impl Prepared {
    pub(super) fn compile(
        group: &FreshRecordGroup,
        source: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        if let Some(declaration) = startup::declared(group)? {
            return Ok(Self::StartupItem(Box::new(startup::Prepared::compile(
                declaration,
                source,
                class,
                plans,
            )?)));
        }
        if let Some(declaration) = analysis::contract(group)? {
            return Ok(Self::ReportedFindingAnomalyAnalysis(Box::new(
                analysis::Prepared::compile(declaration, source, class, plans)?,
            )));
        }
        if finding_graph::contract(group)?.is_some() {
            return Ok(Self::ReportedFindingAttackGraph(Box::new(
                super::finding_attack_graph_projection::Prepared::compile(source, class, plans)?,
            )));
        }
        if let Some(owner) = group.reported_finding_product_source()? {
            if owner != super::finding_reported_product_projection::source_owner(class) {
                return Err(invalid(
                    "Reported Finding product owner differs from its source class",
                ));
            }
            return Ok(Self::ReportedFindingProduct(Box::new(
                super::finding_reported_product_projection::Prepared::compile(
                    source, class, plans,
                )?,
            )));
        }
        if smb_dce_rpc::contract(group)?.is_some() {
            return Ok(Self::SmbDceRpc(smb_dce_rpc::Prepared::compile(
                source, class, plans,
            )?));
        }
        if benchmarks::declared(group)? {
            return Ok(Self::CisBenchmark(benchmarks::Prepared::compile(
                source, class, plans,
            )?));
        }
        if let Some(declaration) = sensors::contract(group)? {
            return Ok(Self::AnalyticSensors(sensors::Prepared::compile(
                declaration,
                source,
                class,
                plans,
            )?));
        }
        if let Some(declaration) = iam::declared(group)? {
            return Ok(Self::IamPrivilege(Box::new(iam::Prepared::compile(
                declaration,
                source,
                class,
                plans,
            )?)));
        }
        if windows_services::declared(group)? {
            return Ok(Self::WindowsServiceNames(
                windows_services::Prepared::compile(source, class, plans)?,
            ));
        }
        if let Some(declaration) = tunnel_ports::contract(group)? {
            return Ok(Self::TunnelPorts(tunnel_ports::Prepared::compile(
                declaration,
                source,
                class,
                plans,
            )?));
        }
        if let Some(declaration) = dhcp_relay::tunnel_contract(group)? {
            return Ok(Self::DhcpRelay(dhcp_relay::Prepared::compile_tunnel(
                declaration,
                source,
                class,
                plans,
            )?));
        }
        if let Some(declaration) = dhcp_relay::contract(group)? {
            return Ok(Self::DhcpRelay(dhcp_relay::Prepared::compile(
                declaration,
                source,
                class,
                plans,
            )?));
        }
        if let Some(declaration) = patch_state_device_os_registry::declaration(group)? {
            return Ok(Self::PatchStateDeviceOs(Box::new(
                patch_state_device_os_registry::Prepared::compile(
                    declaration,
                    source,
                    class,
                    plans,
                )?,
            )));
        }
        if let Some(declaration) = group.config_state_device()? {
            return Ok(Self::ConfigStateDevice(
                config_state_device_registry::Prepared::compile(declaration, source, class, plans)?,
            ));
        }
        if let Some(roles) = group.http_response_roles()? {
            return Ok(Self::HttpResponses(Box::new(
                reported_http_responses::Prepared::compile(roles, source, class, plans)?,
            )));
        }
        if reported_proxy_constructor::recognizes(group)? {
            return Ok(Self::ReportedProxy(Box::new(
                reported_proxy_constructor::Prepared::compile(group, source, class, plans)?,
            )));
        }
        if let Some(role) = group.reported_http_request()? {
            return Ok(Self::ReportedProxyHttpRequest(Box::new(
                reported_proxy_http_request::Prepared::compile(source, class, plans, role)?,
            )));
        }
        if let Some(declaration) = group.osint_malware()? {
            return Ok(Self::OsintMalware(Box::new(
                osint_malware::Prepared::compile(declaration, source, class, plans)?,
            )));
        }
        if let Some(declaration) = group.malware()? {
            return Ok(Self::Malware(Box::new(malware::Prepared::compile(
                declaration,
                source,
                class,
                plans,
            )?)));
        }
        if let Some(declaration) = group.attestations()? {
            return Ok(Self::Attestation(Box::new(
                attestations::Prepared::compile(declaration, source, class, plans)?,
            )));
        }
        if group.is_reporting_metadata()? {
            return Ok(Self::ReportingMetadata(
                reporting_metadata::Prepared::compile(
                    source,
                    class,
                    plans,
                    group.original_syslog_facility(),
                )?,
            ));
        }
        if let Some(placement) = group.scan_placement()? {
            return Ok(Self::ProactiveScan(Box::new(
                proactive_scan::Prepared::compile(source, class, plans, placement)?,
            )));
        }
        let roots = group
            .joint_roots()?
            .unwrap_or(std::slice::from_ref(&group.records));
        Ok(Self::Append(
            plans
                .iter()
                .map(|plan| {
                    roots
                        .iter()
                        .map(|root| fresh::Prepared::compile(root, source, class, plan))
                        .collect()
                })
                .collect::<Result<_, _>>()?,
        ))
    }
    pub(super) fn project(
        &self,
        group: &FreshRecordGroup,
        route: (usize, &ValidationPlan),
        original: (&[u8], &[u8]),
        staged: &str,
        preconditions: &FreshRecordPreconditions,
        associations: &BTreeMap<String, AssociationDeclaration>,
    ) -> Result<(String, FreshRecordGroupResult), Refusal> {
        let result = match self {
            Self::WindowsServiceNames(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::StartupItem(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::IamPrivilege(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::AnalyticSensors(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::CisBenchmark(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::SmbDceRpc(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::Append(routes) => {
                let roots = routes.get(route.0).ok_or(Refusal::Association)?;
                let (first, remaining) = roots.split_first().ok_or(Refusal::Association)?;
                let defer = group.joint_references();
                let mut combined = first.project_staged(
                    original.0,
                    original.1,
                    staged,
                    preconditions,
                    route.1,
                    defer,
                )?;
                for root in remaining {
                    let next = root.project_staged(
                        original.0,
                        original.1,
                        &combined.candidate,
                        preconditions,
                        route.1,
                        defer,
                    )?;
                    combined.candidate = next.candidate;
                    combined.roots.extend(next.roots);
                    combined.fields.extend(next.fields);
                    combined.references.extend(next.references);
                    combined
                        .context_relocations
                        .extend(next.context_relocations);
                    combined
                        .unconverted_source_paths
                        .extend(next.unconverted_source_paths);
                    combined.absent.extend(next.absent);
                    combined.empty_collections.extend(next.empty_collections);
                    SourceAdvisory::append_bounded(
                        &mut combined.source_advisories,
                        next.source_advisories,
                    )?;
                }
                if defer {
                    fresh::Prepared::bind_joint_references(roots, &mut combined, route.1)?;
                }
                combined
            }
            Self::ReportedFindingAnomalyAnalysis(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::ReportedFindingAttackGraph(prepared) => {
                let graph = finding_graph::contract(group)
                    .map_err(|_| Refusal::Representation)?
                    .ok_or(Refusal::Representation)?;
                finding_graph::project(prepared, graph, original, staged, preconditions, route.1)?
            }
            Self::ReportedFindingProduct(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::TunnelPorts(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::DhcpRelay(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::PatchStateDeviceOs(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::ConfigStateDevice(prepared) => {
                prepared.project(route, original, staged, preconditions)?
            }
            Self::HttpResponses(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::ReportedProxy(prepared) => {
                prepared.project(route, original, staged, preconditions, associations)?
            }
            Self::ReportedProxyHttpRequest(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::ReportingMetadata(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::ProactiveScan(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::OsintMalware(prepared) => {
                prepared.project(route, original, staged, preconditions, associations)?
            }
            Self::Malware(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
            Self::Attestation(prepared) => {
                prepared.project(original, staged, preconditions, route.1)?
            }
        };
        Ok((
            result.candidate,
            FreshRecordGroupResult {
                id: group.id.clone(),
                roots: result.roots,
                fields: result.fields,
                references: result.references,
                source_advisories: result.source_advisories,
                context_relocations: result.context_relocations,
                unconverted_source_paths: result.unconverted_source_paths,
                absent: result.absent,
                empty_collections: result.empty_collections,
            },
        ))
    }
}

pub(super) fn optional_group<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<FreshRecordGroup>, D::Error> {
    FreshRecordGroup::deserialize(d).map(Some)
}
