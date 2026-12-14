# Keep the client and server occurrences and their reported algorithms separate.
let ssh = import "ssh_activity_peer_endpoints.ncl" in
let vocabulary = (import "ssh_activity_raw_fingerprint.ncl").rules in
let donor = std.array.first vocabulary in
let role = fun side =>
  let root = "event.ecspect.hassh_%{side}" in
  let hash = "%{root}.fingerprint" in
  let metadata = "objects/extensions/hassh_%{side}" in
  let component = fun field =>
    {
      known_values = (std.record.get field donor).known_values,
      target_path = "%{hash}.%{field}",
      target_label_path = "%{hash}.unmapped.%{field}_label",
      target_unmapped_path = "%{hash}.unmapped.%{field}_code",
    } in
  {
    operation = "reported_hassh",
    source_field = "%{side}_hassh",
    target_path = "%{root}.offered_algorithms",
    target_object = metadata,
    fingerprint = {
      source_field = "fingerprint",
      source_object = "fingerprint",
      target_path = "%{hash}.value",
      metadata_object = "%{metadata}_fingerprint",
      unmapped_object = "%{metadata}_unmapped",
      algorithm = component "algorithm",
      encoding = component "encoding",
      serialization = component "serialization",
      meaning = "Preserve the fingerprint reported for this SSH role and its typed metadata.",
    },
    meaning = "Preserve the reported SSH %{side} HASSH fingerprint and offered algorithm suite in the native role.",
  } in
{
  format_version = ssh.format_version,
  id = "ocsf.ssh_activity.reported_hassh",
  source = ssh.source,
  routes = ssh.routes,
  rules = [role "client", role "server"],
}
