let declaration = (
let previous = (
{"name"="ja4_fingerprint","instantiated_as"="ja4_fingerprints","roles"=["target"],"state_graph"=false,"fields"=[{"path"="event.ecspect.ja4_fingerprints.fingerprint_type_label","type"="keyword",},{"path"="event.ecspect.ja4_fingerprints.fingerprint_type","type"="keyword","allowed_values"=["tls_client","tls_server","http_client","latency","x509","ssh","tcp_client","tcp_server","tcp_scan"],},{"path"="event.ecspect.ja4_fingerprints.value","type"="keyword",},{"path"="event.ecspect.ja4_fingerprints.section_a","type"="keyword",},{"path"="event.ecspect.ja4_fingerprints.section_b","type"="keyword",},{"path"="event.ecspect.ja4_fingerprints.section_c","type"="keyword",},{"path"="event.ecspect.ja4_fingerprints.section_d","type"="keyword",}],}

) in
let new = import "../../../library/network-file-reported-context.ncl" in
new.extend_object "ja4_fingerprint" previous

) in
std.record.remove "fields" declaration & {
  fields = std.array.filter (fun field => field.type != "object") declaration.fields,
}
