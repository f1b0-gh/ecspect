let seed = import "network_activity_original_size.ncl" in
{
  format_version = seed.format_version,
  id = "ocsf.network_activity.endpoint_assignment",
  source = seed.source,
  routes = std.array.map (fun route =>
    let identities = std.array.map (fun pair => {
      source_path = [pair.source], source_object = "network_endpoint",
      target_owner = pair.target,
      when_present = ["is_src_dst_assignment_known", "initiator_id", "initiator"],
      witnesses = [
        {source_field="ip", target_field="ip", comparison="ip", anchor=true},
        {source_field="hostname", target_field="domain", comparison="text", anchor=true},
        {source_field="port", target_field="port", comparison="port", anchor=false},
      ],
      meaning = "Bind the source and native singleton peer before projecting any assignment assertion or label. At least one matching IP or exact nonblank hostname is required. Every supplied declared witness must exist on both sides and agree; ports are exact integers in 0..65535, never an identity by themselves. IPs compare by parsed address (IPv6 textual variants accepted), hostnames exactly without DNS/case/NAT inference. No endpoint swap or array occurrence selection. Unknown, Other and label-only remain source observations but still require the same peer binding. UID-only/interface-only evidence requires a separate qualified reference route and is not inferred here.",
    }) [{source="src_endpoint", target="source"}, {source="dst_endpoint", target="destination"}] in
    (
    if route.target.kind == "event" then
      (std.record.remove "target" route) & {
        target = (std.record.remove "profiles" route.target) & {
          profiles = route.target.profiles @ ["profiles/network/network_endpoint_assignment"],
        },
      }
    else route) & {source_identities=identities}
  ) seed.routes,
  rules = [{
    operation = "identity_boolean",
    source_field = "is_src_dst_assignment_known",
    target_path = "event.ecspect.network.source_destination_assignment_known",
    target_object = "objects/extensions/network_endpoint_assignment",
    meaning = "Preserve the producer's endpoint assignment assertion: true identifies source/destination as initiator/responder; false does not assert those roles. Absence is not false. Null and non-booleans are refused. This source field is deprecated since OCSF 1.9.0 in favor of initiator_id. When both are supplied, the shared native profile admits only true/Source and false/Unknown; contradictory known roles and unproven Other coexistence are refused atomically. Do not reorder endpoints, infer direction or client/server, or invent the replacement field. Source and context remain intact.",
  }, {
    operation = "paired_enumeration",
    source_field = "initiator_id",
    source_label_field = "initiator",
    target_path = "event.ecspect.network.initiator",
    target_label_path = "event.ecspect.network.initiator_label",
    target_unmapped_path = "event.ecspect.network.unmapped_initiator_code",
    target_object = "objects/extensions/network_endpoint_assignment",
    require_other_label = true,
    target_validation = "supplied_context",
    known_values = [
      { source_id = 0, target_value = "unknown" },
      { source_id = 1, target_value = "source" },
      { source_id = 2, target_value = "destination" },
    ],
    meaning = "Preserve the reported initiator relative to unchanged source/destination endpoints. Unknown (0) maps to explicit unknown, distinct from absence. Source Endpoint (1) and Destination Endpoint (2) map to source and destination without endpoint reordering or client/server inference. A supplied known label must equal its pinned caption; no label is fabricated. Label alone stays uninterpreted. Other (99) retains its code and a nonblank source-specific label without a normalized initiator. When the deprecated boolean coexists, admit only true/Source or false/Unknown; refuse contradictions and Other whose compatibility is unproven, without choosing a precedence. This policy is stricter than structural OCSF validation. Independent protocol, classification, ECS admission and all other source conversion obligations remain in force.",
  }],
}
