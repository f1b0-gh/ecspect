# OCSF 1.10.0 class-occurrence decisions for the 297 additions to the delivery scope.
# Each digest identifies the complete compiled class attribute, including profile and enum.
# A mapped object row identifies only the fields supported by its occurrence-specific audit.

let source_only = fun why recovery note => {
  disposition = "accepted_source_only", reason = why, alternative = recovery,
  evidence = [note, "crates/ecspect-core/src/conversion.rs#Projection"], targets = [],
} in
let mapped = fun why behavior authority destinations => {
  disposition = "mapped", reason = why, alternative = behavior,
  evidence = [authority], targets = destinations,
} in
let occurrence = fun owner field definition reviewed =>
  let sources = reviewed.evidence @ ["reference/ocsf/1.10.0.ncl", "crates/ecspect-core/reference/ecs/9.5.0.ncl"] in
  std.record.remove "evidence" reviewed & {
    canonical = "classes.%{owner}.attributes.%{field}", definition_sha256 = definition, evidence = sources,
  } in

let action = mapped
  "The event-level security-control decision and its independently supplied label carry a different meaning from the transfer activity and its outcome."
  "Project the source code through the security-control table. Preserve a supplied label and require producer text for Other."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.action_label"] in

let action_id = mapped
  "The event-level security-control decision and its independently supplied label carry a different meaning from the transfer activity and its outcome."
  "Project the source code through the security-control table. Preserve a supplied label and require producer text for Other."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.action_unmapped_code", "event.ecspect.security_control.reported_decision"] in

let activity_id = source_only
  "The registered 4015 route reads all six activity IDs. Query, response, generic traffic, zone transfer and the unclassified fallback capture route selection, but no writer encodes the complete source activity ID into a normalized field."
  "Use Projection.report.route for the selected activity. Keep the exact OCSF ID for distinguishing Notify, Transfer, Unknown and Other."
  "crates/ecspect-core/src/conversion.rs" in

let activity_name = source_only
  "The optional source activity label includes producer-defined text for Other. The target route selects a native activity using the numeric ID and never writes this label."
  "Read the original activity_name with activity_id. Preserve producer spelling on Other."
  "crates/ecspect-core/src/conversion.rs" in

let actor = source_only
  "The initiating actor may be a user, process, or service. Native preparation refused the reported-actor constructor because the selected DNS schema lacks its unconditional ecspect.target.reported_source_actor owner."
  "Retain the complete actor object. Explicitly attach its reported user, executing process or service to the event's actor reference before using the corresponding ECS role."
  "catalogue/objects/extensions/actor_observation/main.ncl" in

let additional_firewall_rules = source_only
  "Repeated evaluations may cite the same rule with distinct decisions. ECS rule.id, rule.name and the native triggering firewall rule owner describe a rule, while event.outcome is an event result."
  "Preserve each evaluation and its own action_id, disposition_id and match_details by array index. A future writer needs one evaluation occurrence per element, separate from firewall_rule, including duplicates."
  "catalogue/objects/extensions/firewall_rule_context/main.ncl" in

let ai_agent = source_only
  "An autonomous AI agent is the operation's actor. ECS gen_ai.agent.name and gen_ai.agent.id describe selected leaves. A UID, numeric UID, UUID and nested model may identify different source entities."
  "Read ai_agent and its nested ai_model from the same input occurrence. Verify a single owner and namespace before assigning the gen_ai.agent identity."
  "catalogue/objects/extensions/reported_ai_agent_ocsf_fields/main.ncl" in

let ai_capability = source_only
  "An MCP capability can be a tool, resource or prompt. ECS gen_ai.tool.name applies to the tool branch only. Capability UID, namespace, declared contracts, fingerprints and unverified safety hints form one declaration."
  "Read the capability object in the original event. A tool-only projection must discriminate type_id and bind name, namespace and tool identity together. Keep the resource and prompt branches distinct."
  "catalogue/objects/native/gen_ai_agent/main.ncl" in

let ai_model = source_only
  "A direct model invocation is distinct from an agent's nested model. ECS gen_ai.request.model and gen_ai.response.model identify different legs and a generic ai_model lacks that direction."
  "Retain the operation's ai_model. Select a request or response model only when a source attribute or a verified call reference supplies that role."
  "catalogue/objects/extensions/reported_ai_model_ocsf_fields/main.ncl" in

let ai_status = source_only
  "OCSF groups permission-result and stop-reason code/label pairs per operation. ECS gen_ai.response.finish_reasons is a model response field and supplies no matching permission-decision owner."
  "Read ai_status.permission_result_id and stop_reason_id with their labels. Only emit a response finish reason with an independently identified model response and a reviewed stop vocabulary."
  "catalogue/objects/native/gen_ai_message_context/main.ncl" in

let api = source_only
  "The API call object describes invocation, operation, service and request or response. A DNS transaction or DNS client need not be the same API call."
  "Keep api.operation and related call metadata together. A future route must attach this event-level API occurrence independently of the DNS header and peer references."
  "catalogue/objects/extensions/event_api_context/main.ncl" in

let app_name = mapped
  "The detected network application describes traffic identification independently of the DNS header or reporting application."
  "Apply the registered Unicode lowercase transformation to network.application."
  "correspondences/native/1.10.0/dns_zone_transfer_network_fields.ncl"
  ["network.application"] in

let app_protocol_name = mapped
  "The producer's layer-seven protocol name must agree with the independently supplied DNS context on event routes."
  "Lowercase the reported name, verify the DNS guard, and refuse a conflicting protocol."
  "correspondences/native/1.10.0/dns_zone_transfer_network_fields.ncl"
  ["network.protocol"] in

let attacks = source_only
  "OCSF supplies ordered attack occurrences, each with corresponding tactics, techniques and subtechniques. Flat independent ECS threat.technique and threat.tactic values lose their pairing."
  "Traverse each original attacks element and its nested terms. Allocate separate tactic/technique references for repeated attack elements before publishing threat fields."
  "catalogue/objects/extensions/event_attack_links/main.ncl" in

let attestation_list = mapped
  "The source can supply multiple independent attestations and signatures over this event."
  "Allocate distinct attestations and their signatures in source order. The projection preserves evidence without verifying a signature."
  "correspondences/native/1.10.0/dns_zone_transfer_attestations.ncl"
  ["event.ecspect.attestations"] in

let authority = mapped
  "Each authority resource record belongs to the DNS Authority section, distinct from both the zone's transfer list and the Additional section."
  "Create one authority occurrence per element with its RDATA, owner, class, TTL and type. Keep duplicate source records and distinct event references."
  "correspondences/native/1.10.0/dns_zone_transfer_authority.ncl"
  ["ecspect.target.dns_supplementary_record", "event.ecspect.dns.authority_refs"] in

let authorizations = mapped
  "Each event-level authorization can have its own decision, policy, and policy group."
  "Create separate authorization occurrences and policy references, retaining equal-looking repeats and source member advisories."
  "correspondences/native/1.10.0/dns_zone_transfer_authorizations.ncl"
  ["event.ecspect.security_control.authorizations"] in

let category_name = source_only
  "The source category caption names the OCSF Network Activity category. ECS event.category is a controlled category vector and the native routes validate separately supplied network context."
  "Read the OCSF caption with category_uid. Use the already validated native category only for native routing."
  "crates/ecspect-core/src/conversion.rs" in

let category_uid = source_only
  "The numeric OCSF category UID is a source-header guard. ECS event.category is a different string vocabulary and the guard emits no numeric category field."
  "Retain category_uid=4 when supplied. Consult the projection refusal for category mismatch rather than synthesizing a category from a failed header."
  "crates/ecspect-core/src/conversion.rs" in

let class_name = source_only
  "The class caption identifies the OCSF 4015 schema. The native DNS class also hosts ordinary per-name DNS events and cannot carry that distinction alone."
  "Read class_name with class_uid. Resolve the 4015 source schema when interpreting zone-specific fields."
  "catalogue/events/network/dns/metadata.ncl" in

let class_uid = source_only
  "The class UID must equal 4015 before this conversion can select a route. The shared native class DNS covers multiple OCSF classes and has no one-to-one numeric identity."
  "Read class_uid in the input or the source identity on the prepared plan. Reject mismatches before reusing a target DNS event."
  "crates/ecspect-core/src/conversion.rs" in

let cloud = source_only
  "The optional cloud profile's required cloud identifies the environment that created this event. ECS cloud, cloud.origin and cloud.target refer to different possible roles."
  "Read the original cloud account, provider, region and resource details together. Select a native cloud owner only with evidence for the event-origin role."
  "catalogue/objects/native/origin_cloud/main.ncl" in

let confidence = mapped
  "This is confidence in a security control or alert, separate from confidence in an enriched indicator."
  "Apply the security-control confidence vocabulary with the source label and explicit unknown or Other handling."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.confidence_label"] in

let confidence_id = mapped
  "This is confidence in a security control or alert, separate from confidence in an enriched indicator."
  "Apply the security-control confidence vocabulary with the source label and explicit unknown or Other handling."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.confidence", "event.ecspect.security_control.confidence_unmapped_code"] in

let confidence_score = mapped
  "The producer's finer-grained confidence score is an integer on its own scale."
  "Preserve exact signed values. The native decimal fallback carries integers outside signed 64-bit range."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.confidence_score", "event.ecspect.security_control.confidence_score_decimal"] in

let connection_info = mapped
  "The principal connection and its session carry independently observed connection values. The proxy leg can describe a different connection."
  "Require original peer identity witnesses before reusing network fields. Allocate connection and session occurrences separately and retain reported ICMP diagnostics."
  "correspondences/native/1.10.0/dns_zone_transfer_connection_info.ncl"
  ["ecspect.target.connection_observation", "ecspect.target.connection_observation.network_ref"] in

let count = mapped
  "The source reports how many events were aggregated rather than the number of records transferred or packets captured."
  "Preserve the reported count. Absence and zero have different meanings."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["event.ecspect.aggregation.count"] in

let cumulative_traffic = mapped
  "These are totals since the flow started. An event-level delta and a proxy leg can carry similarly named independent counters."
  "Validate both original peer identities, preserve the cumulative observation and window, and retain the three unconverted data-byte counters explicitly."
  "correspondences/native/1.10.0/dns_zone_transfer_cumulative_traffic.ncl"
  ["ecspect.target.event.cumulative_traffic_ref", "event.ecspect.cumulative_traffic_observation"] in

let delegation = source_only
  "The AI authorization delegation links operations independently of sessions and traces. Mapping it to trace.id or session.id would identify another entity."
  "Preserve the delegation identity, delegated audience and scopes. Join across events using the reported delegation identifiers and their source namespace."
  "correspondences/native/1.10.0/upgrade-owned.ncl" in

let device = source_only
  "The device is the host where the activity was observed. It may differ from both nameservers and from an independent network observer."
  "Use the original device occurrence and its identifiers. A native host or observer projection must establish which target owner is represented before populating it."
  "catalogue/objects/extensions/host_observation/main.ncl" in

let disposition = mapped
  "This is the outcome of the event-level control decision. Additional per-rule evaluations each have their own disposition."
  "Preserve the control disposition, raw Other code and label in the security-control fields."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.disposition_label"] in

let disposition_id = mapped
  "This is the outcome of the event-level control decision. Additional per-rule evaluations each have their own disposition."
  "Preserve the control disposition, raw Other code and label in the security-control fields."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.disposition", "event.ecspect.security_control.disposition_unmapped_code"] in

let dns_additional = source_only
  "OCSF 4015 provides one Additional section per individual DNS message, unlike 4003's separately named query_additional and response_additional. NOTIFY exchanges and transfer summaries have no single packet side."
  "Retain dns_additional.records and its optional tsig at the same section. A future writer can select query-side on activity 1 or response-side on 2 and must treat 3 and 4 explicitly."
  "correspondences/native/1.10.0/dns_supplementary_records.ncl" in

let dns_zone = mapped
  "The source identifies the zone apex as the QNAME for transfer messages and NOTIFY. ECS dns.question.name represents that reported name."
  "Copy the full QNAME exactly, including case and the final root dot. Use the independent DNS target context on the selected activity."
  "correspondences/native/1.10.0/dns_zone_transfer_zone_name.ncl"
  ["dns.question.name"] in

let dst_endpoint = mapped
  "The destination singleton identifies the responding endpoint. A DNS server IP can equal another observed value without identifying the same occurrence."
  "Write or verify the destination IP, exact hostname and port and attach the destination endpoint reference, independently of the initiator."
  "correspondences/native/1.10.0/dns_zone_transfer_peers.ncl"
  ["ecspect.target.endpoint_observation.native_ref", "ecspect.target.event.dst_endpoint_ref"] in

let duration = mapped
  "The source duration describes the aggregation window in milliseconds. ECS event.duration uses nanoseconds."
  "Require the aggregation preconditions and check exact multiplication and agreement with supplied time boundaries."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["event.duration"] in

let end_time = mapped
  "These are epoch and datetime forms of the latest observation in an event aggregate."
  "Require the aggregate and consistent temporal boundaries and write event.end in UTC."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["event.end"] in

let end_time_dt = mapped
  "These are epoch and datetime forms of the latest observation in an event aggregate."
  "Require the aggregate and consistent temporal boundaries and write event.end in UTC."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["event.end"] in

let enrichments = source_only
  "The array qualifies other event attributes with independently sourced enrichment objects. It need not describe threat intelligence or an indicator match."
  "Read each original enrichment and its attribute_name or path before associating external data. An indicator enrichment requires that explicit owner."
  "catalogue/objects/extensions/enrichment_observation/main.ncl" in

let firewall_rule = mapped
  "The single triggering firewall rule is separate from the repeated additional evaluations and can be absent while they exist."
  "Create a separate generating-rule occurrence with its rule facts, including the reported rate limit and match details."
  "correspondences/native/1.10.0/dns_zone_transfer_firewall_rule.ncl"
  ["event.ecspect.security_control.firewall_rule_ref", "rule"] in

let is_alert = mapped
  "This boolean states whether the reporter regards the event as an alertable signal."
  "Copy true or false without deriving event.kind or inferring the value from severity."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.is_alert"] in

let is_declared_incident = source_only
  "The reporter states whether its organization declared the finding an incident. ECS event.kind=alert and the OCSF incident workflow both carry different facts. A false declaration is meaningful."
  "Read the original boolean, preserving absent and false. A consumer's incident workflow needs a separate declaration field with reporter provenance."
  "catalogue/objects/extensions/finding_traits/main.ncl" in

let ja4_fingerprint_list = source_only
  "A JA4+ list may contain fingerprints for different methods or endpoints. ECS tls.client.ja3 and tls.server.ja3s use different algorithms and roles."
  "Retain each method, fingerprint value and producer-provided role in source order. Authenticate the client/server owner before emitting a role-specific JA4 value."
  "catalogue/objects/extensions/ja4_fingerprint/main.ncl" in

let likelihood = source_only
  "The reported label accompanies likelihood_id and may carry producer text for Other. threat.indicator.confidence describes confidence in an indicator, a separate assessment."
  "Retain the reported likelihood with likelihood_id and any source score. Only normalize it with a finding-likelihood vocabulary that preserves Other and the source label."
  "catalogue/objects/extensions/security_control/main.ncl" in

let likelihood_id = source_only
  "The ordinal 0,1–5,99 denotes the probability of threat success or occurrence. ECS event.risk_score and event.severity use different dimensions and units."
  "Read the code and label as an OCSF likelihood pair. Keep Unknown and Other distinct and preserve the producer label on Other."
  "catalogue/objects/extensions/security_control/main.ncl" in

let likelihood_score = source_only
  "OCSF leaves the producer's numeric likelihood scale unspecified. ECS event.risk_score_norm implies a normalized risk scale and threat.indicator.confidence qualifies an indicator."
  "Retain the integer score and producer identity. Require a producer-specific calibrated probability scale before numeric comparison."
  "catalogue/objects/extensions/security_control/main.ncl" in

let load_balancer = source_only
  "The load-balancer profile reports the intermediary distributing connections. The DNS source peer, responder and observation point can all be different devices."
  "Read load_balancer in the original event and bind its own identity and distribution role before writing any network peer or observer field."
  "catalogue/objects/native/observer/main.ncl" in

let malware = source_only
  "Reported malware occurrences can carry independent identities, classifications and file links. Threat indicators, DNS answer addresses and the transferred zones describe other objects."
  "Retain each malware observation and any associated file reference. Publish a native malware record only after same-occurrence allocation."
  "catalogue/objects/extensions/malware_observation/main.ncl" in

let malware_scan_info = source_only
  "The scan job that identified malware has a separate owner and timing from the zone-transfer event and its aggregation window."
  "Read the scan job state and timestamps from malware_scan_info. Keep the scan's identity and reported tool alongside the scan result."
  "catalogue/objects/extensions/malware_scan_context/main.ncl" in

let message = source_only
  "The source event summary has the semantic ECS destination message. ECS 9.5 declares it match_only_text. The scalar text operations currently support keyword and wildcard only."
  "Keep the exact source message text. Extend the scalar text admission to an explicitly selected match_only_text target before publishing a message projection."
  "crates/ecspect-core/src/conversion/contract.rs" in

let message_context = source_only
  "This projection covers the AI communication context's UID pair without interpreting the rest of the session or messages. The audit links individual source members under their own canonical objects and supplies no verified row for this whole class attribute."
  "Preserve UID and numeric UID together under event.ecspect.ai_message_context. Read other message context directly from the source. Read the original /message_context for the complete class occurrence."
  "correspondences/native/1.10.0/dns_zone_transfer_message_identity.ncl" in

let metadata = source_only
  "The registered projection covers the identities of the producing product and schema extensions inside metadata. Its claim is limited to these named members. The audit links individual source members under their own canonical objects and supplies no verified row for this whole class attribute."
  "Use the paired text and numeric UID representations on their selected product or extension owners. Read all remaining metadata members in the original record. Read the original /metadata for the complete class occurrence."
  "correspondences/native/1.10.0/dns_zone_transfer_evidence_fields.ncl" in

let network_observation_point = mapped
  "The explicitly third-party endpoint can be projected under the Neither observation code without using either DNS peer as the observer."
  "Project the observed endpoint's IP, hostname and port only under the third-party observation owner. Other endpoint details remain available in the original event."
  "correspondences/native/1.10.0/dns_zone_transfer_network_fields.ncl"
  ["event.ecspect.network_observation.endpoint"] in

let num_records = source_only
  "The transferred record count may be supplied without any resource records. ECS dns.answers counts no zone-wide records and network.packets counts transport packets."
  "Retain the integer num_records on the transfer. Never compute it from the optional records array or a packet count."
  "catalogue/objects/native/dns/main.ncl" in

let observables = source_only
  "Each OCSF observable identifies a type, path and value in an event. A recipe declaration or a related.ip list cannot encode arbitrary source paths, composite roles and repeated occurrences."
  "Keep the original observable's type_id, name and value together. Resolve its event-relative source path before associating it with a normalized recipe."
  "crates/ecspect-core/src/observables.rs" in

let observation_point = mapped
  "The categorical observation point identifies source, destination, or a third-party observation position."
  "Preserve the OCSF point ID and label with its native observation vocabulary. Keep the observer identity independent."
  "correspondences/native/1.10.0/dns_zone_transfer_network_fields.ncl"
  ["event.ecspect.network_observation.point_label"] in

let observation_point_id = mapped
  "The categorical observation point identifies source, destination, or a third-party observation position."
  "Preserve the OCSF point ID and label with its native observation vocabulary. Keep the observer identity independent."
  "correspondences/native/1.10.0/dns_zone_transfer_network_fields.ncl"
  ["event.ecspect.network_observation.point", "event.ecspect.network_observation.unmapped_point_code"] in

let osint = source_only
  "The registered branch covers the confidence code and label on each associated OSINT indicator occurrence. It does not represent every field of that indicator. The audit links individual source members under their own canonical objects and supplies no verified row for this whole class attribute."
  "Use the same-occurrence enrichment association for indicator confidence and preserve other OSINT facts in the original event. Read the original /osint for the complete class occurrence."
  "correspondences/native/1.10.0/dns_zone_transfer_evidence_fields.ncl" in

let packet_list = mapped
  "The producer supplied separate captured packets with encoding, format and byte boundaries."
  "Create one packet occurrence per element, retaining its reported encoded payload, sequence, source and offsets without protocol decoding."
  "correspondences/native/1.10.0/dns_zone_transfer_packet_list.ncl"
  ["event.ecspect.packet"] in

let physical_site = source_only
  "The site UID, name, building, floor and site_zone describe where the activity occurred. ECS observer.geo and host.geo identify a device location. Neither establishes that the device and event site coincide."
  "Read the event’s physical_site directly. The standalone records/physical_site can validate the original site/zone members after preserving their event association. It supplies no event attachment."
  "catalogue/records/physical_site/main.ncl" in

let policy = source_only
  "The policy that triggered the control is a separate entity from the event's triggering rule and policies within authorizations."
  "Read the event policy object and preserve its policy UID. Establish a control-policy reference before attaching it to a rule or authorization owner."
  "catalogue/objects/extensions/policy_metadata/main.ncl" in

let proxy = source_only
  "The new class inherits /proxy, already deprecated since 1.1.0 in the dictionary. Its declared successor is the sibling /proxy_endpoint. The 4015 proxy connection constructor can use /proxy.ip or hostname as an identity witness for proxy_connection_info. It writes no standalone proxy object."
  "Read the original /proxy. On this connection route a legacy identity must match original context. Carry both source slots separately, including conflicts, and consult the release-specific successor annotation."
  "migration/ocsf-1.10.0/deprecations.json" in

let proxy_connection_info = mapped
  "The source explicitly supplies the proxy-to-remote connection, with its own direction, network facts and session."
  "Use the proxy connection constructor and its own occurrence references. Preserve a simultaneously supplied principal connection."
  "correspondences/native/1.10.0/dns_zone_transfer_proxy_connection_info.ncl"
  ["event.ecspect.proxy_connection_observation", "event.ecspect.proxy_connection_observation.network_ref", "event.ecspect.proxy_connection_observation.proxy_ref"] in

let proxy_endpoint = source_only
  "The deprecation annotation designates /proxy_endpoint as the class-level successor to /proxy since 1.1.0. The connection writer reads the legacy sibling as an optional witness. The recursive /proxy/proxy_endpoint relay path is a third, separate path."
  "Read /proxy_endpoint directly from the source. It supplies no substitute legacy witness. Preserve independent or conflicting sibling objects and their original paths."
  "crates/ecspect-core/tests/dns_zone_transfer.rs" in

let proxy_http_request = source_only
  "This HTTP request travels from the proxy to the remote server. The DNS event and a primary HTTP request may describe other protocol legs."
  "Read proxy_http_request with its proxy and remote-server identities. A native writer must bind a proxy-leg request occurrence before emitting HTTP fields."
  "correspondences/native/1.10.0/scoped-network_file_activity-proxy-http-request.ncl" in

let proxy_http_response = source_only
  "The response is from the remote server to the proxy and must not overwrite an event's independently supplied HTTP response."
  "Preserve the response and its peer direction under proxy_http_response. Require a proxy-leg response reference before assigning status or headers."
  "correspondences/native/1.10.0/scoped-network_file_activity-http-responses.ncl" in

let proxy_tls = source_only
  "The TLS session between the proxy and remote server has different peer roles from the DNS event's own tls session."
  "Read the proxy_tls handshake and certificates under that leg. Match both peer identities before exposing client/server TLS data."
  "catalogue/objects/extensions/network_proxy_link/main.ncl" in

let proxy_traffic = mapped
  "The proxy-to-remote traffic and window are distinct from the ordinary and cumulative counters."
  "Use the proxy traffic owner and independently authenticated proxy endpoint context, retaining its directional counts and separate observation occurrence."
  "correspondences/native/1.10.0/dns_zone_transfer_proxy_traffic.ncl"
  ["ecspect.target.event.proxy_traffic_ref", "event.ecspect.proxy_traffic_observation"] in

let raw_data = source_only
  "OCSF raw_data and ECS event.original describe the pre-normalization payload. The selected event and unclassified schemas allow event.original without explicitly declaring scalar cardinality. Native identity_string preparation rejects that writer."
  "Read raw_data verbatim from the source. Add an explicit scalar event.original on all six selected routes and rerun conflict, retry and byte-preservation tests before publishing it."
  "catalogue/records/unclassified/event-core.ncl" in

let raw_data_hash = mapped
  "The fingerprint identifies the pre-normalization payload. Its algorithm and value are independent of synthesized DNS records."
  "Preserve the reported fingerprint family and digest in the verified branch. Other algorithms and unsupported values follow the registration's explicit rules."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["event.hash"] in

let raw_data_size = mapped
  "This is the size of the original producer payload in bytes."
  "Preserve the reported byte count. Never calculate it from the serialized OCSF or ECS event."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["event.ecspect.original.size"] in

let rcode = mapped
  "The release-specific 4015 header uses the same complete RCODE domain and captions as the DNS header operation. Grouped codes and producer-specific Other have independent encodings."
  "Use the original event header reference, write known response codes on dns.response_code, and retain group or Other evidence and the supplied label on the same header."
  "correspondences/native/1.10.0/dns_zone_transfer_response_code.ncl"
  ["dns.ecspect.header.response_code_label"] in

let rcode_id = mapped
  "The release-specific 4015 header uses the same complete RCODE domain and captions as the DNS header operation. Grouped codes and producer-specific Other have independent encodings."
  "Use the original event header reference, write known response codes on dns.response_code, and retain group or Other evidence and the supplied label on the same header."
  "correspondences/native/1.10.0/dns_zone_transfer_response_code.ncl"
  ["dns.ecspect.header.response_code_group", "dns.ecspect.header.unmapped_response_code", "dns.response_code"] in

let records = source_only
  "OCSF carries complete AXFR zone records or an IXFR delta, potentially across many messages. ECS dns.answers describes answers for one response, and the authority section is a different list."
  "Retain each records entry in order with hostname, type, class, TTL and RDATA. A future transfer writer must preserve per-transfer membership and full-versus-delta semantics."
  "catalogue/objects/native/dns/main.ncl" in

let resolved_time = source_only
  "The incident reached status_id=4 at this timestamp. Its end_time denotes the last contributing event, and its time denotes creation, update or closure. ECS event.end cannot identify which clock was supplied."
  "Read resolved_time in epoch milliseconds and its datetime alias together. A future incident lifecycle writer must require Resolved and reject disagreement between the two representations."
  "crates/ecspect-core/src/conversion/temporal.rs" in

let resolved_time_dt = source_only
  "The datetime profile spelling denotes the same resolution instant as resolved_time. The contributing event window and incident reporting time are separate instants."
  "Read resolved_time_dt alongside resolved_time and status_id. Normalize the offset only after checking that the epoch and alias identify exactly the same instant."
  "crates/ecspect-core/src/conversion/temporal.rs" in

let risk_details = mapped
  "The free-form risk explanation describes the producer’s risk assessment independently of a DNS response, security decision and event status."
  "Preserve the exact text including empty strings and Unicode on the reported security-control risk detail."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.risk_details"] in

let risk_level = mapped
  "This is an ordinal source risk assessment. Its Info value, numerical score, severity and confidence carry different meanings."
  "Apply the OCSF risk vocabulary, retaining the supplied label and Other code where present."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.risk_level_label"] in

let risk_level_id = mapped
  "This is an ordinal source risk assessment. Its Info value, numerical score, severity and confidence carry different meanings."
  "Apply the OCSF risk vocabulary, retaining the supplied label and Other code where present."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.risk_level", "event.ecspect.security_control.risk_unmapped_code"] in

let risk_score = mapped
  "The source reports an exact integer risk score on its own scale. The native security-control score preserves values that cannot be represented exactly by an ECS float."
  "Use a signed long where possible and the exclusive bounded canonical decimal fallback otherwise. Preserve negative values, zero and absence separately."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.security_control.reported_risk_score", "event.ecspect.security_control.reported_risk_score_decimal"] in

let severity = mapped
  "The source's enumerated severity and its optional label express severity for this event."
  "Preserve the OCSF integer severity and explicitly supplied label. Other requires the producer's text."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["log.level"] in

let severity_id = mapped
  "The source's enumerated severity and its optional label express severity for this event."
  "Preserve the OCSF integer severity and explicitly supplied label. Other requires the producer's text."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.severity"] in

let soa = source_only
  "The current SOA, including the secondary's starting IXFR serial, has names, serial and four independently unit-bearing intervals. ECS dns.answers.data carries textual RDATA. It has no parsed before-SOA object."
  "Read the /soa occurrence, retaining its sequence_number and interval units. Keep it independent of /updated_soa when comparing serials."
  "catalogue/objects/native/dns/main.ncl" in

let src_endpoint = mapped
  "The source singleton is the initiating endpoint of this connection. The target observation and peer role keep it distinct from the responder even at an equal IP."
  "Write or verify the source IP, exact hostname and port and attach the source endpoint reference. Port alone cannot identify an existing peer."
  "correspondences/native/1.10.0/dns_zone_transfer_peers.ncl"
  ["ecspect.target.endpoint_observation.native_ref", "ecspect.target.event.src_endpoint_ref"] in

let start_time = mapped
  "These are epoch and datetime forms of the earliest observation in an event aggregate."
  "Require the aggregate, reject disagreement between aliases or the primary time, and write event.start in UTC."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["event.start"] in

let start_time_dt = mapped
  "These are epoch and datetime forms of the earliest observation in an event aggregate."
  "Require the aggregate, reject disagreement between aliases or the primary time, and write event.start in UTC."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["event.start"] in

let status = mapped
  "The source reports the outcome of the transfer or the acknowledgement, separately from a DNS response code or control decision."
  "Apply the registered status vocabulary, preserving the status label and unmatched source status."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.result.status_label"] in

let status_code = mapped
  "The free-form source status can retain leading zeros and vendor spelling independently of normalized outcome or RCODE."
  "Copy the producer's status code without numeric parsing or protocol inference."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.result.status_code"] in

let status_detail = source_only
  "The text may be a success explanation or troubleshooting context. ECS event.reason describes why an event happened. The reported status_code preserves a code only."
  "Read the original status_detail with status_id and status_code. Use a distinct result-detail text field for faithful normalized access."
  "catalogue/objects/extensions/event_result/main.ncl" in

let status_id = mapped
  "The source reports the outcome of the transfer or the acknowledgement, separately from a DNS response code or control decision."
  "Apply the registered status vocabulary, preserving the status label and unmatched source status."
  "correspondences/native/1.10.0/dns_zone_transfer_control_fields.ncl"
  ["event.ecspect.result.unmapped_status_code", "event.outcome"] in

let terminating_signal = source_only
  "The reported POSIX signal name can describe either delivery or actual termination. ECS process.exit_code is a resulting exit status and cannot distinguish those cases."
  "Keep the exact signal label with the normalized terminating_signal_id. Preserve the producer's name for Other, and do not manufacture a shell-style exit status."
  "catalogue/objects/native/process/main.ncl" in

let terminating_signal_id = source_only
  "OCSF normalizes fatal POSIX signals using Linux x86/ARM numbers. Other architectures map by name and a sent signal need not terminate the process. ECS process.exit_code describes a different observation."
  "Retain the source ID and label with process identity. Require separate evidence of exit before using a supplied exit_code."
  "correspondences/native/1.10.0/process_activity_exit_code.ncl" in

let time = mapped
  "OCSF's required occurrence epoch and optional datetime spelling identify the primary DNS event time."
  "Retain UTC millisecond precision on @timestamp and reject inconsistent aliases."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["@timestamp"] in

let time_dt = mapped
  "OCSF's required occurrence epoch and optional datetime spelling identify the primary DNS event time."
  "Retain UTC millisecond precision on @timestamp and reject inconsistent aliases."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["@timestamp"] in

let timezone_offset = mapped
  "The producer reports the UTC offset of ordinary event time as signed minutes."
  "Encode the same offset as an ECS signed HH:mm differential without inferring a geographical timezone."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["event.timezone"] in

let tls = source_only
  "The TLS handshake on the principal leg differs from proxy_tls. Native preparation refused the inherited TLS constructor because the DNS selection lacks an unconditional ecspect.target.reported_tls owner."
  "Retain the tls occurrence and bind the reported endpoint or certificate identities before writing role-specific TLS fields."
  "correspondences/native/1.10.0/network_file_activity_reported_tls.ncl" in

let traffic = mapped
  "These counters cover one observation or delta and have directional source and destination owners."
  "Validate both original peers and attach bounded exact counters to the current traffic occurrence, separately from cumulative and proxy data."
  "correspondences/native/1.10.0/dns_zone_transfer_traffic.ncl"
  ["ecspect.target.event.traffic_ref", "event.ecspect.traffic_observation"] in

let transaction_id = source_only
  "Class 4015 defines a 16-bit numeric packet ID. ECS dns.id is keyword. The existing 4003 integer fallback explicitly stores DNS Activity's reported value and does not enforce the 4015 wire range."
  "Read transaction_id and require 0–65535 before a future lossless decimal-text writer targets dns.id. Keep request/response matching scoped to the communicating peers."
  "correspondences/native/1.10.0/dns_activity_reported_scalar_fields.ncl" in

let transfer_type = source_only
  "The source label describes requested AXFR/IXFR on requests, delivered transfer type on responses and summaries, and no transfer type for NOTIFY. ECS dns.question.type only denotes the requested RR type."
  "Read the label with transfer_type_id and activity_id. Never infer the delivered type from a request, because IXFR can receive a full transfer."
  "catalogue/objects/native/dns/main.ncl" in

let transfer_type_id = source_only
  "Codes 1 and 2 distinguish full and incremental transfers but their requested/delivered role depends on activity. The 0 and 99 codes carry distinct meanings and NOTIFY has no transfer type."
  "Keep the reported numeric code, the source label and the activity together. A future writer must model requested and delivered transfer types independently."
  "catalogue/objects/native/dns/main.ncl" in

let type_name = source_only
  "The OCSF type caption combines the class and source activity. Native query, response and traffic activities can also represent events originating in class 4003."
  "Preserve the producer's type_name with its type_uid and originating class. Do not recover it from ecspect.activity alone."
  "catalogue/events/network/dns/metadata.ncl" in

let type_uid = source_only
  "OCSF type_uid combines class_uid*100+activity_id. The header checker verifies that arithmetic when supplied. ECS event.code can represent a producer event code and has no 4015 type-UID writer."
  "Read the original type_uid and the checked numeric class and activity. Reject inconsistent combinations."
  "crates/ecspect-core/src/conversion.rs" in

let unmapped = mapped
  "OCSF's unmapped object is the producer-specific remainder, separate from the entire original payload."
  "Serialize that object into the dedicated native unmapped JSON text carrier, preserving the original event."
  "correspondences/native/1.10.0/dns_zone_transfer_event_fields.ncl"
  ["event.ecspect.original.unmapped_json"] in

let updated_soa = source_only
  "The post-transfer SOA establishes the serial reached by a transfer, distinct from the current or requested starting SOA. ECS has no parsed after-transfer SOA destination."
  "Read /updated_soa and its sequence_number and duration-unit records directly from the source. Keep its references separate from /soa, including repeated equal values."
  "catalogue/objects/native/dns/main.ncl" in

[
  occurrence "account_change" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "account_change" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "account_change" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "account_change" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "admin_group_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "api_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "api_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "api_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "application_error" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "application_error" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "application_error" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "application_lifecycle" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "application_lifecycle" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "application_lifecycle" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "application_security_posture_finding" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "application_security_posture_finding" "is_declared_incident" "1ad61874fd0884e7918b4535fe69f12c00c5a2cda831e0b59cd9c946461e27d3" is_declared_incident,
  occurrence "application_security_posture_finding" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "authentication" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "authentication" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "authentication" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "authentication" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "authorize_session" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "authorize_session" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "authorize_session" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "authorize_session" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "base_event" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "clipboard_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "clipboard_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "clipboard_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "cloud_resources_inventory_info" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "compliance_finding" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "compliance_finding" "is_declared_incident" "1ad61874fd0884e7918b4535fe69f12c00c5a2cda831e0b59cd9c946461e27d3" is_declared_incident,
  occurrence "compliance_finding" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "config_state" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "data_security_finding" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "data_security_finding" "is_declared_incident" "1ad61874fd0884e7918b4535fe69f12c00c5a2cda831e0b59cd9c946461e27d3" is_declared_incident,
  occurrence "data_security_finding" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "datastore_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "datastore_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "datastore_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "detection_finding" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "detection_finding" "is_declared_incident" "1ad61874fd0884e7918b4535fe69f12c00c5a2cda831e0b59cd9c946461e27d3" is_declared_incident,
  occurrence "detection_finding" "likelihood" "24ee0d813a6881a7bad58935d088b2bfffecba8acca7cad7b3f0794cb1a2f5b0" likelihood,
  occurrence "detection_finding" "likelihood_id" "4271fef9ed50694e0fd21e162330c5f7cfcef650a37bed8a87ca3c5e42c516c4" likelihood_id,
  occurrence "detection_finding" "likelihood_score" "b3cb9300956064705f9357788b181d34286279e6c0626f4bfe29c0d546902399" likelihood_score,
  occurrence "detection_finding" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "device_config_state_change" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "device_power_state_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "device_power_state_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "device_power_state_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "dhcp_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "dhcp_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "dhcp_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "dns_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "dns_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "dns_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "dns_zone_transfer_activity" "action" "45edef58a909b12592f8397471ef9bfbe94836f184e8c656dba222ae040dd3c7" action,
  occurrence "dns_zone_transfer_activity" "action_id" "e74dc7f81c691bb013104e4686185f9bb079885b3e495f3be57391080be47bf7" action_id,
  occurrence "dns_zone_transfer_activity" "activity_id" "79f28b08dc1505312396da8c8d366f4eb3364c83ccd751002eed6edec8b36789" activity_id,
  occurrence "dns_zone_transfer_activity" "activity_name" "5fb45562fa4f7413cf7c5741a1235d88bb768abfc5557f1094ee2c8a80ee7356" activity_name,
  occurrence "dns_zone_transfer_activity" "actor" "290eb1cfc07458707478ff615c2907b443677de77a5b97b534892c69a7820648" actor,
  occurrence "dns_zone_transfer_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "dns_zone_transfer_activity" "ai_agent" "7a4767490a9ecdc82412d156a0ea2e9ad1b99d81377eda31b7fb38365146c5a8" ai_agent,
  occurrence "dns_zone_transfer_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "dns_zone_transfer_activity" "ai_model" "6b669db7595d58eac2652de2f29f5eab1537165eae2fc07365336166cf1ca109" ai_model,
  occurrence "dns_zone_transfer_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "dns_zone_transfer_activity" "api" "dc8d837583b89515d436bfc2c014f77d040a7b59c311d3c160e7717adb45ab88" api,
  occurrence "dns_zone_transfer_activity" "app_name" "0bed9fa065fc7f4db849c9349450d099dd0ad21dc8697f8cb97e1c6ca7f091a6" app_name,
  occurrence "dns_zone_transfer_activity" "app_protocol_name" "4e419b01034f5327a3bb5400450a30b9454ad44f982f8507aea2a357f600d90b" app_protocol_name,
  occurrence "dns_zone_transfer_activity" "attacks" "20e6d2563cbb771fd5ad5547923185880f165e75433190d4b04c324d2ab0162d" attacks,
  occurrence "dns_zone_transfer_activity" "attestation_list" "f369ca8dde7d7ddc17bed0ff85434507b8bbe430bf857f92c55e784677c73d6d" attestation_list,
  occurrence "dns_zone_transfer_activity" "authority" "9192caecdb5e956a501ee815011b8e56004ed2af27e4c1cbf984496ca4c1a415" authority,
  occurrence "dns_zone_transfer_activity" "authorizations" "89c74a565159c9f99a599cd8e045a113babcc49dc3991f69ef8859d0003499d4" authorizations,
  occurrence "dns_zone_transfer_activity" "category_name" "e565008033328eb283c5ee41d0f7bd99f6889743c7f4a4653be0a55dbb646137" category_name,
  occurrence "dns_zone_transfer_activity" "category_uid" "987b2e5072f4f1943d4d819f795597e3f2b57a8a7267bd281de7fddc8f3c0720" category_uid,
  occurrence "dns_zone_transfer_activity" "class_name" "6ecc817742941a6924795e5d8e1b4f28fb943d4ad0227a36b6d3aa3b8a063a3c" class_name,
  occurrence "dns_zone_transfer_activity" "class_uid" "5d76518c4e78e338c4d23ee8776ba067b26e46fcc70f3a48e732e7aff51aa4d5" class_uid,
  occurrence "dns_zone_transfer_activity" "cloud" "7f6ac3a89cda60b5efd5e7d89b9f75b11c142cfc9270b59821716827dd726152" cloud,
  occurrence "dns_zone_transfer_activity" "confidence" "0bf745be7b8557d7037d0d38e36c0ee11e532e878f0c9460f9365b1e47d26578" confidence,
  occurrence "dns_zone_transfer_activity" "confidence_id" "c7e44c8e94f8d4bf34fb9555f81a2177b50610b1793b69da4fbdbfce467af541" confidence_id,
  occurrence "dns_zone_transfer_activity" "confidence_score" "1e72a41974c325472c3d4367695e4a1bbb02abcaa00e7a17b4c967f1ad751261" confidence_score,
  occurrence "dns_zone_transfer_activity" "connection_info" "a1e70016b32084dfb81f49d5795dbce3cd148d0bc13e0ec0e6bcbef860edcb62" connection_info,
  occurrence "dns_zone_transfer_activity" "count" "451b413a1bceea2c01784f1f8333a59b0e465ebba0932c1a7709e521c2f92563" count,
  occurrence "dns_zone_transfer_activity" "cumulative_traffic" "3b1cb45500d4e2f335ca31014fa26a0b4c0a68266c5169f12eb5e82072a59b3c" cumulative_traffic,
  occurrence "dns_zone_transfer_activity" "delegation" "30467e90617cf0f8b44eecc494fa024cd5ea4b3d3a053520fc0dd53831d192fd" delegation,
  occurrence "dns_zone_transfer_activity" "device" "a3988cc2820e7dbe3a0fd7a9d37977aca0bb7105c9411363c28239a553c34b07" device,
  occurrence "dns_zone_transfer_activity" "disposition" "aacf2aeed69e1e6a1472a7ecce69509660b4527b7521aa2aabbe172945ef0cba" disposition,
  occurrence "dns_zone_transfer_activity" "disposition_id" "200a8904ac66f1b8a05b2a431bfaf1045a7a5aca0977d09f43be4f6c57e667d7" disposition_id,
  occurrence "dns_zone_transfer_activity" "dns_additional" "6372c72a10acb5048be5862863a0554ca3d458699f59ef5a7506be28a6a48336" dns_additional,
  occurrence "dns_zone_transfer_activity" "dns_zone" "c479c266e284281006fad70775e361164f351f3d217f8e923ab682ae8146bbf0" dns_zone,
  occurrence "dns_zone_transfer_activity" "dst_endpoint" "e6bfd0ead2d20f7afd95672ce29f0f146fbb2418e5b33e83a170b5996c722c5b" dst_endpoint,
  occurrence "dns_zone_transfer_activity" "duration" "05d88832e6d1317ffa4ea22361d31b29be44cea687748fc1cf5c9fd6ec22dd63" duration,
  occurrence "dns_zone_transfer_activity" "end_time" "9aff08cbd1e99860e99f4cc754b2ba6e10909047beeb9e54a4d1fc92ff3228da" end_time,
  occurrence "dns_zone_transfer_activity" "end_time_dt" "8e23723f888bdd796b116ce410bc92b7ed63c328a55aecaca93b8f9497834240" end_time_dt,
  occurrence "dns_zone_transfer_activity" "enrichments" "8af574af848e907ef0d96d99b76cc498442805de2ea5ab94217742e1f7dfa5b9" enrichments,
  occurrence "dns_zone_transfer_activity" "firewall_rule" "edd7ae1095275396221e5859f138b2770904c74e3f9ffec7ff5493d9a1f01250" firewall_rule,
  occurrence "dns_zone_transfer_activity" "is_alert" "909812bc209ddb5514dcbaa10f696138690bf5f05891f99354ce6f4f56acdcca" is_alert,
  occurrence "dns_zone_transfer_activity" "ja4_fingerprint_list" "716318b007ea9c9a4680db95f9085ef296740990e37726a57cefb1fb6c721bb3" ja4_fingerprint_list,
  occurrence "dns_zone_transfer_activity" "load_balancer" "bf57f333cfa837d72083a1c519d8d126a78f8aa9f8a0ea7db7d5ce1692d57a04" load_balancer,
  occurrence "dns_zone_transfer_activity" "malware" "3db2e63a301a500744e7761b913c2796ab8db8cc63ba65aa355dc7f30f824c3e" malware,
  occurrence "dns_zone_transfer_activity" "malware_scan_info" "e89074b602b62718d15efbbcd5ad4b4a03aa2b05e53104253d8d2661f174e337" malware_scan_info,
  occurrence "dns_zone_transfer_activity" "message" "3f8f40993a0a35f41e28f5477e078998a1d5bc6afff701d97a0ec1625eed8ba8" message,
  occurrence "dns_zone_transfer_activity" "message_context" "30c2177ceca876cad7580de6301e1813414d7daa0c4edefb6fbb6b2bf7fd65ce" message_context,
  occurrence "dns_zone_transfer_activity" "metadata" "d48887e9fad7d4566b46dcf913e0bcd16457d0ae98a9d555a1bf822281c03f6c" metadata,
  occurrence "dns_zone_transfer_activity" "network_observation_point" "ff1bf986dff3540d8d486c3f87715a328c13553d873845da73fb29d8ae1e9847" network_observation_point,
  occurrence "dns_zone_transfer_activity" "num_records" "edd97afba08c3527afaa606e17e61b07d50ae2a2fe1e9033b10bc4003b08f74a" num_records,
  occurrence "dns_zone_transfer_activity" "observables" "d82edb92dd7b2f22f33bc586068aff4404cdf01f621c8544325b1688564f6dfe" observables,
  occurrence "dns_zone_transfer_activity" "observation_point" "e78afc51339161af123797734fe4b666aca8f6e1b604af22ea82b2016324453b" observation_point,
  occurrence "dns_zone_transfer_activity" "observation_point_id" "fbbf8d30e6282e4282998df352dd6faf0f60b74b5c58a98fb74f320bfb4e6c4c" observation_point_id,
  occurrence "dns_zone_transfer_activity" "osint" "1972ef596a864ecfebeec8a7170f56ef50221a0574bffd9d73ed0ca9d3f9b2df" osint,
  occurrence "dns_zone_transfer_activity" "packet_list" "afbd157767de66af9e5e0a2a197b94571f47ca3baf23f842cb218bf2bc0b216e" packet_list,
  occurrence "dns_zone_transfer_activity" "policy" "d28987c57f0752aced76556bdebe47a67241ec56127e45b4ea87e19ae89abd04" policy,
  occurrence "dns_zone_transfer_activity" "proxy" "7cd78741ad96fb33a44e07639b43030c3b5aaa24a382710cfc65c79ed3a9c05b" proxy,
  occurrence "dns_zone_transfer_activity" "proxy_connection_info" "60410f21005fc70ecee6c18b32cd3bd0b5fbbe40dc4ef420b416f6bf6ed44153" proxy_connection_info,
  occurrence "dns_zone_transfer_activity" "proxy_endpoint" "2665256b4a4f56e49d3196a08d9a08976c8619d54d13f61a08096d8ca621f3d3" proxy_endpoint,
  occurrence "dns_zone_transfer_activity" "proxy_http_request" "934419f0737287b1c8d5615f82dad7170090b5d4fe5bdfbff6b25639b90ea837" proxy_http_request,
  occurrence "dns_zone_transfer_activity" "proxy_http_response" "17c3cdd80f1367734ec1927393cff7de1098814f44d7b8ff55d5cb815f193de9" proxy_http_response,
  occurrence "dns_zone_transfer_activity" "proxy_tls" "b9a3c0425d139ee2b79a70e01fbf8700f005db9ab2b297a80512dbb12cd0a75c" proxy_tls,
  occurrence "dns_zone_transfer_activity" "proxy_traffic" "300c9de9fa146f2aa2d55dc5eedc28d299def605a1c3c267e6dff984c25b847f" proxy_traffic,
  occurrence "dns_zone_transfer_activity" "raw_data" "e02ef55364f9b80ca9b5b4721ee599707193adcf334a16580aff9ca2687bcc79" raw_data,
  occurrence "dns_zone_transfer_activity" "raw_data_hash" "03dd67e7305426d12d372e272a6ad26bf7f8a56e756dc9b43037e6a8ce535a1a" raw_data_hash,
  occurrence "dns_zone_transfer_activity" "raw_data_size" "0d4d847b2daae07b1a61b58017edc859055a2cbf1437daafc2133dc1af51a08d" raw_data_size,
  occurrence "dns_zone_transfer_activity" "rcode" "3bffb8ff75b4e88f911b9f0a1accfe3ad64bdd786f6432de99d3e47c003c66b3" rcode,
  occurrence "dns_zone_transfer_activity" "rcode_id" "2fe9e87c9a2f0d415d8fd8b98cbe1f7eee4950eab65aeb0edff34771ebde4cd1" rcode_id,
  occurrence "dns_zone_transfer_activity" "records" "48ffc735bb50f4658005f14aa7472dc3e6d2a0ae5204293b967cb827ac465ed1" records,
  occurrence "dns_zone_transfer_activity" "risk_details" "a1757b3272252a995b173683aba3a4126822a7d9badad66210f5c9aff2d11d9b" risk_details,
  occurrence "dns_zone_transfer_activity" "risk_level" "34e5c4d2a27a31db11d41f1ec004d15046c3da9a28677cb6fa18dc81066b6906" risk_level,
  occurrence "dns_zone_transfer_activity" "risk_level_id" "b75572db81ef7704d58de426b77895907588a8a60488c092a747504c5845142c" risk_level_id,
  occurrence "dns_zone_transfer_activity" "risk_score" "b0c69f4f20459e336aa3ecfa8f3511cd72628893014404de9b53f3012142e87f" risk_score,
  occurrence "dns_zone_transfer_activity" "severity" "80984456aac13988619153cb86e3c6207459023bae630b8b0ae64f8ec1007617" severity,
  occurrence "dns_zone_transfer_activity" "severity_id" "4814d7882063cedf970801abec1b9e0195e81e6caa76ddc69c835e0a5efcb2a6" severity_id,
  occurrence "dns_zone_transfer_activity" "soa" "ec6247165526a22c5aaf2f061a5bd8a1f418f3068dd3c8aaa961043b7ab034f2" soa,
  occurrence "dns_zone_transfer_activity" "src_endpoint" "63c5739b0ab6192da1f93faa2e9e766b349afc38f930758c85ea25593048b319" src_endpoint,
  occurrence "dns_zone_transfer_activity" "start_time" "1643f1db4c69574cd92cf07080a3d95e119256efd527ec102d27129429ff7582" start_time,
  occurrence "dns_zone_transfer_activity" "start_time_dt" "1121a1d572925b098b56bb7652418aead3bfdf17d599816ac1dd8c27e24f716f" start_time_dt,
  occurrence "dns_zone_transfer_activity" "status" "f9fd5f99d538fdeb0479cc5233b492d7d250ed5452148f0329e81dad5a901f5c" status,
  occurrence "dns_zone_transfer_activity" "status_code" "aa8bbbcd73dffeae64a325af1402ed09e2622a08040114f735d0280d8478b88f" status_code,
  occurrence "dns_zone_transfer_activity" "status_detail" "31fb1dab7d0d4e5720f8ec320a920b45c61a6b5f58e3c6e3ec5ce55a267d6aa7" status_detail,
  occurrence "dns_zone_transfer_activity" "status_id" "baf2d4be4b254a3a807cf197335f7d89d5a750c44f7e69f158614986f84faa90" status_id,
  occurrence "dns_zone_transfer_activity" "time" "623f346738b32419d857367eaee001a6501cc571849e6c125b3111d4caa96c7d" time,
  occurrence "dns_zone_transfer_activity" "time_dt" "ad5f1f97f75e57e8a059d5dc1dd4033a95a4febed8c4d01ae97097eef0089428" time_dt,
  occurrence "dns_zone_transfer_activity" "timezone_offset" "ae3dd22f032c20c871cad22b2ee5a1f9336f19018a9081564c3377df1857df17" timezone_offset,
  occurrence "dns_zone_transfer_activity" "tls" "29c43089a69f5368c909ea27f571a088e7d2d5e00607a5f605094e39704cfc77" tls,
  occurrence "dns_zone_transfer_activity" "traffic" "937d02e1e259d1002a423ba3e2b980616a6b87643527e204ad1dca9882013edc" traffic,
  occurrence "dns_zone_transfer_activity" "transaction_id" "ae1682cb787e6e8b449177fe91aac91871b128767979de9852176f96acd73284" transaction_id,
  occurrence "dns_zone_transfer_activity" "transfer_type" "6918304808ea0b228eeb709d3891d99b0ddca82de34c8001e72a1df335b86ea2" transfer_type,
  occurrence "dns_zone_transfer_activity" "transfer_type_id" "eb8f5114c892b1a80f34e0838e8710f72cf94391f4293544179f0e0a03d50c10" transfer_type_id,
  occurrence "dns_zone_transfer_activity" "type_name" "e303b33db5588a5f6ce0f0c42bfcd9c9d95b6d51c2eb543af728ce4b21b63e7e" type_name,
  occurrence "dns_zone_transfer_activity" "type_uid" "ad2e736f406980c7f007a38631a6db42aab8a1db546053ca9d26aa2b104790c0" type_uid,
  occurrence "dns_zone_transfer_activity" "unmapped" "c2e05b84e6b8aee0d6656aa5141e8afe71b225aece91334b60abf0a680ba974f" unmapped,
  occurrence "dns_zone_transfer_activity" "updated_soa" "5bc34fbf5426f39ea578038e5010b77b6bed59e8a87b1885d6c21c5572138614" updated_soa,
  occurrence "email_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "email_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "email_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "email_file_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "email_url_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "entity_management" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "entity_management" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "entity_management" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "entity_management" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "event_log_actvity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "event_log_actvity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "event_log_actvity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "evidence_info" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "file_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "file_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "file_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "file_hosting" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "file_hosting" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "file_hosting" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "file_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "file_remediation_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "folder_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "ftp_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "ftp_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "ftp_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "group_management" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "group_management" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "group_management" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "group_management" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "http_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "http_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "http_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "iam_analysis_finding" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "iam_analysis_finding" "is_declared_incident" "1ad61874fd0884e7918b4535fe69f12c00c5a2cda831e0b59cd9c946461e27d3" is_declared_incident,
  occurrence "iam_analysis_finding" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "incident_finding" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "incident_finding" "is_declared_incident" "77d509865dac3527334f8bb93e78014f23a46697e9646b219efae0e764a9e5c8" is_declared_incident,
  occurrence "incident_finding" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "incident_finding" "resolved_time" "9142b95a5d8f66601d9698be8d76a585dc55817bff65cfab4275affdd83c3fcf" resolved_time,
  occurrence "incident_finding" "resolved_time_dt" "51ded331c650346ac43dad68801e010bc6cdcbdc81ca46d811984282ff401d76" resolved_time_dt,
  occurrence "inventory_info" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "job_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "kernel_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "kernel_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "kernel_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "kernel_extension_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "kernel_extension_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "kernel_extension_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "kernel_object_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "memory_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "memory_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "memory_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "module_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "module_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "module_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "module_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "network_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "network_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "network_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "network_connection_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "network_file_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "network_file_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "network_file_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "network_remediation_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "networks_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "ntp_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "ntp_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "ntp_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "osint_inventory_info" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "patch_state" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "peripheral_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "peripheral_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "peripheral_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "peripheral_device_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "process_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "process_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "process_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "process_activity" "terminating_signal" "c73a9deba32f5c54b030b3d4d0235cca38e2fa93e44449a7c45e764e625e51bb" terminating_signal,
  occurrence "process_activity" "terminating_signal_id" "52d5da4a703bd4e240719c9b52a322ada156c77a4424c879738b93dcd62cdf3b" terminating_signal_id,
  occurrence "process_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "process_remediation_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "rdp_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "rdp_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "rdp_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "remediation_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "role_management" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "role_management" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "role_management" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "role_management" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "scan_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "scan_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "scan_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "scheduled_job_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "scheduled_job_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "scheduled_job_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "script_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "script_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "script_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "security_finding" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "service_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "session_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "smb_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "smb_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "smb_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "software_info" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "ssh_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "ssh_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "ssh_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "startup_item_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "tunnel_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "tunnel_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "tunnel_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "user_access" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "user_access" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "user_access" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "user_access" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "user_inventory" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "user_management" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "user_management" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "user_management" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "user_management" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "user_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "vulnerability_finding" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "vulnerability_finding" "is_declared_incident" "1ad61874fd0884e7918b4535fe69f12c00c5a2cda831e0b59cd9c946461e27d3" is_declared_incident,
  occurrence "vulnerability_finding" "physical_site" "d58b30afe387ab0129136e3c7fe799ac0c3718cc34ce1b0f5d1b2942a07cbf6e" physical_site,
  occurrence "web_resource_access_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "web_resource_access_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "web_resource_access_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "web_resources_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "web_resources_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "web_resources_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "win/prefetch_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "win/registry_key_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "win/registry_key_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "win/registry_key_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "win/registry_key_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "win/registry_value_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "win/registry_value_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "win/registry_value_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "win/registry_value_query" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "win/windows_resource_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "win/windows_resource_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "win/windows_resource_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
  occurrence "win/windows_service_activity" "additional_firewall_rules" "e14163f1897ad6e80d80772cf816bfb683d6800c8646e74995ea617bf52ab0b1" additional_firewall_rules,
  occurrence "win/windows_service_activity" "ai_capability" "e5a901bc5f458bffc2e26b632868ab44f422d2ab0bf8e004755f91d44b6a8649" ai_capability,
  occurrence "win/windows_service_activity" "ai_status" "e15df22a8c72b47676bbce08d629b43a548eaf631bb653c3bf492f66e0b06876" ai_status,
]
