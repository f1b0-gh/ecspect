let ecspect_shared_0 = {"vulnerability-id"="vulnerability.id","vulnerability-enumeration"="vulnerability.enumeration"} in
let ecspect_shared_1 = ["url","threat.indicator.url","threat.enrichments.indicator.url"] in
# Select existing facts. Ambiguous native IDs require checked occurrence references.
let field = fun scope leaf => { path = "%{scope}.%{leaf}", owner = scope } in
let simple = fun kind bindings => { value_type = kind, fields = bindings } in
let fields = fun scopes leaf => std.array.map (fun scope => field scope leaf) scopes in
let cloud = ["cloud", "cloud.origin", "cloud.target"] in
let geo = ["source.geo", "destination.geo", "client.geo", "server.geo", "host.geo",
           "host.target.geo", "observer.geo", "threat.indicator.geo", "threat.enrichments.indicator.geo"] in
let groups = ["group", "user.group", "user.target.group", "user.effective.group",
              "process.group", "process.parent.group"] in
let observation = "event.ecspect.observable_observation" in
let selected = fun binding_name target_path => (field observation "value_ref") & {
  selector = { kind = "reference", schema = "events/identity/authentication",
               binding = "observable_%{binding_name}_value", target = target_path },
} in
let direct_fingerprints = ["event.ecspect.hassh_client.fingerprint", "event.ecspect.hassh_server.fingerprint"] in
let referenced_fingerprint = "ecspect.target.endpoint_fingerprint" in
let fingerprint_value = fun scope => if scope == referenced_fingerprint then "value_ref" else "value" in
let fingerprint_scopes = direct_fingerprints @ [referenced_fingerprint] in
let fingerprint_context = fun scope => fields [scope] "encoding" @ fields [scope] "serialization"
  @ fields [scope] "algorithm"
  @ (if scope == referenced_fingerprint then std.array.map (field scope)
      ["algorithm_label", "unmapped_algorithm_code", "encoding_label", "unmapped_encoding_code",
       "serialization_label", "unmapped_serialization_code"]
     else std.array.map (field scope) ["unmapped.algorithm_code", "unmapped.algorithm_label",
       "unmapped.encoding_code", "unmapped.encoding_label", "unmapped.serialization_code", "unmapped.serialization_label"]) in
let fingerprint_association = fun scope => {
  fields = { "network-fingerprint-value" = "%{scope}.%{fingerprint_value scope}" },
  context_fields = fingerprint_context scope,
} in
let ja4_scope = "event.ecspect.ja4_fingerprints" in
let ja4_association = {
  fields = { "ja4-value" = "%{ja4_scope}.value" },
  context_fields = std.array.map (field ja4_scope)
    ["fingerprint_type", "fingerprint_type_label", "section_a", "section_b", "section_c", "section_d",
     "unmapped.fingerprint_type_code", "unmapped.fingerprint_type_label"],
} in
{
  subnet = (simple "cidr" [field "threat.indicator.ecspect.indicator" "subnet",
    field "entity.target.ecspect.whois" "subnet", field observation "network_prefix"])
    & { description = "Observed IPv4/IPv6 CIDR prefix; retains original spelling and host bits. A mask, prefix length or IP alone is not a subnet value." },
  "process-pid" = (simple "integer" (fields ["process", "process.parent"] "pid"))
    & { description = "Native signed 64-bit PID, not an instance identity. Reuse across hosts and time remains possible; retain the occurrence owner." },
  "uri-port" = simple "port" (fields ecspect_shared_1 "port"),
  country = (simple "string" (fields geo "country_iso_code" @ [field observation "seen_country"]))
    & { description = "Native country code. ECS string typing alone does not certify uppercase ISO 3166-1 Alpha-2 membership." },
  "geo-city" = simple "string" (fields geo "city_name"),
  "geo-region" = simple "string" (fields geo "region_name"),
  "geo-region-code" = (simple "string" (fields geo "region_iso_code"))
    & { description = "Native subdivision code (e.g. CH-VD), not the human-readable region name. ISO membership is a producer qualification." },
  "geo-postal-code" = simple "string" (fields geo "postal_code"),
  "geo-point" = (simple "geo_point" (fields geo "location"))
    & { description = "Native point preserved as a numeric lat/lon object, longitude-first coordinate tuple, GeoJSON Point or geohash. Exact representation lookup only; no geospatial normalization. Lists of points retain each pointer, numeric tuples stay atomic." },
  "geo-location" = {
    required_observables = ["geo-point"],
    optional_observables = ["country", "geo-city", "geo-region-code", "geo-postal-code"],
    associations = std.array.map (fun scope => {
      fields = { "geo-point" = "%{scope}.location" },
      optional_fields = { country = "%{scope}.country_iso_code", "geo-city" = "%{scope}.city_name",
        "geo-region-code" = "%{scope}.region_iso_code", "geo-postal-code" = "%{scope}.postal_code" },
      context_fields = std.array.map (field scope) ["continent_name", "name", "region_name", "timezone",
        "ecspect.context.provider", "ecspect.context.is_on_premises", "ecspect.context.isp_name",
        "ecspect.context.geodetic_altitude", "ecspect.context.pressure_altitude",
        "ecspect.context.geodetic_vertical_accuracy", "ecspect.context.horizontal_accuracy"],
    }) geo,
    description = "Point and reported geographic metadata from the same native owner. Accuracy/altitude retain source strings, units and special labels; no inferred altitude from a third coordinate, ISP organization, or missing coordinate.",
  },
  "group-id" = simple "string" (fields groups "id"),
  "group-name" = simple "string" (fields groups "name"),
  "cloud-account-id" = simple "string" (fields cloud "account.id"),
  "cloud-account-name" = simple "string" (fields cloud "account.name"),
  "cloud-project-id" = simple "string" (fields cloud "project.id"),
  "cloud-project-name" = simple "string" (fields cloud "project.name"),
  "observed-account-name" = simple "string" [selected "user_account_name" "user.name"],
  "observed-account-name-organization" = simple "string" [selected "cloud_account_name_organization" "organization.name"],
  "observed-account-name-target" = simple "string" [selected "user_account_name_user_target" "user.target.name"],
  "observed-account-name-effective" = simple "string" [selected "user_account_name_user_effective" "user.effective.name"],
  "observed-account-name-source" = simple "string" [selected "user_account_name_source_user" "source.user.name"],
  "observed-account-name-destination" = simple "string" [selected "user_account_name_destination_user" "destination.user.name"],
  "observed-account-name-client" = simple "string" [selected "user_account_name_client_user" "client.user.name"],
  "observed-account-name-server" = simple "string" [selected "user_account_name_server_user" "server.user.name"],
  "observed-account-id" = simple "string" [selected "user_account_uid" "user.id"],
  "observed-account-id-organization" = simple "string" [selected "cloud_account_uid_organization" "organization.id"],
  "observed-account-id-target" = simple "string" [selected "user_account_uid_user_target" "user.target.id"],
  "observed-account-id-effective" = simple "string" [selected "user_account_uid_user_effective" "user.effective.id"],
  "observed-account-id-source" = simple "string" [selected "user_account_uid_source_user" "source.user.id"],
  "observed-account-id-destination" = simple "string" [selected "user_account_uid_destination_user" "destination.user.id"],
  "observed-account-id-client" = simple "string" [selected "user_account_uid_client_user" "client.user.id"],
  "observed-account-id-server" = simple "string" [selected "user_account_uid_server_user" "server.user.id"],
  "observed-hostname" = simple "string" [selected "seen_hostname" "related.hosts"],
  "email-observed-thread-id" = simple "string" [selected "email_uid" "email.ecspect.source.thread_id"],
  "uri-full" = simple "string" (fields ecspect_shared_1 "full"),
  "service-command-line" = simple "string" (fields ["ecspect.target.service", "ecspect.target.service_observation"] "command_line"),
  "job-command-line" = simple "string" [field "ecspect.target.job_action" "command_line"],
  "registry-key-path" = (simple "string" [selected "registry_key_path" "registry.path"])
    & { description = "Full key path explicitly classified by the source reference. A bare registry.key or registry.path may omit the hive or include a value suffix and is not selected." },
  "device-observed-id" = simple "string" [selected "mobile_device_uid" "device.id"],
  "host-endpoint-id" = simple "string" [selected "host_device_uid" "host.id"],
  "cloud-endpoint-id" = simple "string" [selected "endpoint_instance_uid" "cloud.instance.id"],
  "cloud-origin-endpoint-id" = simple "string" [selected "endpoint_instance_uid_cloud_origin" "cloud.origin.instance.id"],
  "cloud-target-endpoint-id" = simple "string" [selected "endpoint_instance_uid_cloud_target" "cloud.target.instance.id"],
  "resource-id" = (simple "string" (fields cloud "instance.id" @ [selected "target_resource_uid" "entity.target.id"]))
    & { description = "Cloud instance IDs and explicitly referenced resource IDs; a plain entity.target.id without the qualified reference is not selected." },
  "resource-name" = simple "string" (fields cloud "instance.name" @ [selected "target_resource_name" "entity.target.name"]),
  "credential-id" = (simple "string" [selected "credential_uid" "entity.target.id"])
    & { description = "Credential identifier selected by an existing owner-checked credential observation; never a secret or a user ID." },
  "vulnerability-id" = (simple "string" [field "vulnerability" "id"])
    & { description = "Native vulnerability identifier without an inferred enumeration; use the conditional CVE/CWE selections for a qualified family." },
  "vulnerability-enumeration" = simple "string" [field "vulnerability" "enumeration"],
  "cve-id" = {
    required_observables = ["vulnerability-id", "vulnerability-enumeration"],
    associations = [{ fields = ecspect_shared_0,
      conditions = [{ field = "vulnerability.enumeration", equals = "CVE" }],
    }],
  },
  "cwe-id" = {
    required_observables = ["vulnerability-id", "vulnerability-enumeration"],
    associations = [{ fields = ecspect_shared_0,
      conditions = [{ field = "vulnerability.enumeration", equals = "CWE" }],
    }],
  },
  "cve-observed-id" = simple "string" [selected "cve_uid" "vulnerability.id"],
  "cwe-observed-id" = simple "string" [selected "cwe_uid" "vulnerability.id"],
  "advisory-id" = simple "string" [selected "target_advisory_uid" "entity.target.id", field observation "advisory_record_uid"],
  "endpoint-id" = (simple "string" [selected "target_endpoint_uid" "entity.target.id"])
    & { description = "Explicit endpoint identity reference. Neither an IP/port pair nor an unqualified host ID establishes this role." },
  "iam-role-id" = simple "string" [selected "iam_role_uid" "entity.target.id"],
  "iam-role-name" = (simple "string" [selected "iam_role_name" "entity.target.name"])
    & { description = "Explicit IAM role occurrence, distinct from a role assignment, group or user." },
  "user-role-name" = (simple "string" (fields ["user", "user.target", "user.effective"] "roles"))
    & { description = "Assigned role names; assignment alone does not establish a standalone IAM role object or identifier." },
  "container-id" = simple "string" [field "container" "id"],
  "container-name" = simple "string" [field "container" "name"],
  "container-image-name" = simple "string" [field "container" "image.name"],
  "container-image-hash" = (simple "string" [field "container" "image.hash.all"])
    & { description = "Native image digest strings retain their algorithm prefixes; never treated as container instance IDs or implicitly as SHA-256." },
  container = {
    required_observables = ["container-id"],
    optional_observables = ["container-name", "container-image-name"],
    associations = [{ fields = { "container-id" = "container.id" },
      optional_fields = { "container-name" = "container.name", "container-image-name" = "container.image.name" },
      context_fields = [field "container" "runtime", field "container" "image.hash.all", field "container" "image.tag"],
    }],
    description = "Observed container instance and optional same-owner image context. Does not reconstruct a complete OCSF Container object.",
  },
  "script-content" = (simple "string" [field "ecspect.target.script" "content",
    field "entity.target.ecspect.script" "content", field observation "script_content"])
    & { description = "Observed script text only; it may be truncated. OCSF long_string metadata is not part of this scalar; select script for declared truncation context." },
  script = {
    required_observables = ["script-content"],
    associations = std.array.map (fun scope => {
      fields = { "script-content" = "%{scope}.content" },
      context_fields = [field scope "content_is_truncated", field scope "content_untruncated_size", field scope "content_untruncated_size_decimal"],
    }) ["ecspect.target.script", "entity.target.ecspect.script"] @ [{
      fields = { "script-content" = "%{observation}.script_content" },
      context_fields = [field observation "script_content_is_truncated",
        field observation "script_content_untruncated_size", field observation "script_content_untruncated_size_decimal"],
    }],
  },
  "device-serial" = simple "string" [field "device" "serial_number"],
  "observer-serial" = simple "string" [field "observer" "serial_number"],
  "volume-serial" = simple "string" [field "volume" "serial_number"],
  sha384 = { required_observables = ["hash"], algorithm = "sha384" },
  imphash = simple "string" (fields ["file", "dll", "process", "process.parent",
    "threat.indicator.file", "threat.enrichments.indicator.file"] "pe.imphash"),
  telfhash = simple "string" (fields ["file", "process", "process.parent",
    "threat.indicator.file", "threat.enrichments.indicator.file"] "elf.telfhash"),
  "network-fingerprint-value" = simple "string" (fields direct_fingerprints "value" @ [
    (field referenced_fingerprint "value_ref") & { selector = { kind = "reference",
      schema = "events/network/network", binding = "endpoint_fingerprint_value", target = "related.hash" } },
  ]),
  "network-fingerprint-algorithm" = simple "string" (fields fingerprint_scopes "algorithm"),
  "network-fingerprint" = {
    required_observables = ["network-fingerprint-value"],
    associations = std.array.map fingerprint_association fingerprint_scopes,
    description = "Value with declared algorithm/encoding/serialization or explicit unmapped codes and labels in the same occurrence. A HASSH carrier never implies the HASSH algorithm. Missing metadata remains missing.",
  },
  ja3 = (simple "string" [field "tls.client" "ja3"])
    & { description = "Reported native TLS ClientHello JA3 fingerprint. Distinct from certificate/file content hashes; extraction does not validate JA3 grammar or recompute the handshake digest." },
  ja3s = (simple "string" [field "tls.server" "ja3s"])
    & { description = "Reported native TLS ServerHello JA3S fingerprint. Distinct from certificate/file content hashes; extraction does not validate JA3S grammar or recompute the handshake digest." },
  "ja4-value" = simple "string" [field ja4_scope "value"],
  "ja4-type" = simple "string" [field ja4_scope "fingerprint_type"],
  "ja4-fingerprint" = {
    required_observables = ["ja4-value"],
    associations = [ja4_association],
    description = "Reported JA4-family value and optional type, independent labels, sections and Unknown/Other codes from the same array occurrence. Missing metadata remains missing; sections are not recombined and no family grammar, source association or digest calculation is certified.",
  },
}
& std.record.from_array (std.array.map (fun pair => {
  field = pair.name,
  value = {
    required_observables = ["ja4-value", "ja4-type"],
    associations = [ja4_association & {
      fields = { "ja4-type" = "%{ja4_scope}.fingerprint_type" },
      conditions = [{ field = "%{ja4_scope}.fingerprint_type", equals = pair.kind }],
    }],
    description = "Reported %{pair.kind} JA4-family occurrence selected by its exact existing type. Unknown/Other labels cannot supply the type; no public family grammar validation or reconstruction from sections is implied.",
  },
}) [
  { name = "ja4", kind = "tls_client" }, { name = "ja4s", kind = "tls_server" },
  { name = "ja4h", kind = "http_client" }, { name = "ja4l", kind = "latency" },
  { name = "ja4x", kind = "x509" }, { name = "ja4ssh", kind = "ssh" },
  { name = "ja4t", kind = "tcp_client" }, { name = "ja4ts", kind = "tcp_server" },
  { name = "ja4tscan", kind = "tcp_scan" },
])
& std.record.from_array (std.array.map (fun pair => {
  field = "network-fingerprint-%{pair.name}",
  value = {
    required_observables = ["network-fingerprint-value", "network-fingerprint-algorithm"],
    associations = std.array.map (fun scope => (fingerprint_association scope) & {
      fields = { "network-fingerprint-algorithm" = "%{scope}.algorithm" },
      conditions = [{ field = "%{scope}.algorithm", equals = pair.algorithm }],
    }) fingerprint_scopes,
  },
}) [
  { name = "md5", algorithm = "md5" }, { name = "sha1", algorithm = "sha1" },
  { name = "sha256", algorithm = "sha256" }, { name = "sha512", algorithm = "sha512" },
  { name = "ssdeep", algorithm = "ssdeep" }, { name = "tlsh", algorithm = "tlsh" },
  { name = "quickxorhash", algorithm = "quickxorhash" }, { name = "sha224", algorithm = "sha224" },
  { name = "sha384", algorithm = "sha384" }, { name = "sha512-224", algorithm = "sha512_224" },
  { name = "sha512-256", algorithm = "sha512_256" }, { name = "sha3-224", algorithm = "sha3_224" },
  { name = "sha3-256", algorithm = "sha3_256" }, { name = "sha3-384", algorithm = "sha3_384" },
  { name = "sha3-512", algorithm = "sha3_512" }, { name = "xxh3-64", algorithm = "xxh3_64" },
  { name = "xxh3-128", algorithm = "xxh3_128" }, { name = "imphash", algorithm = "imphash" },
  { name = "npf", algorithm = "npf" }, { name = "hassh", algorithm = "hassh" },
])
