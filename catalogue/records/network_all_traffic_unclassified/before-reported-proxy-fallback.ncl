let prior=import "../network_cumulative_traffic_unclassified/main.ncl" in
let proxy_component=import "../../library/network-proxy-traffic-schema.ncl" in
let composition=import "../../library/composition.ncl" in
let cfg=import "../../library/network-proxy-traffic.ncl" in
(std.record.remove "schema" prior) & {
 schema=(cfg.without ["fields","record_references"] prior.schema) & {
  fields=composition.fields {base=prior.schema.fields,proxy=proxy_component.fields},
  record_references=composition.fields {base=prior.schema.record_references,proxy=proxy_component.record_references},
 },
}
