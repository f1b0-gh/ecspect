let base = import "before-proxy-main.ncl" in
let proxy = import "../../../library/proxy-native-candidate.ncl" in
let active_schema = proxy.extend base.schema in
(std.record.remove "schema" base) & {schema = active_schema & {
  fields = {"event.ecspect.file_result.ref"={"cardinality"="scalar"}},
  record_references = {"reported_file_result"={"source"={"root"="event.ecspect.file_result.ref"},"target"={"root"="file","variant"="related_file"}}},
}}

