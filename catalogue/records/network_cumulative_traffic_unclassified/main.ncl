let prior = import "../network_traffic_unclassified/main.ncl" in
let cumulative_component = import "../../library/network-cumulative-traffic-schema.ncl" in
let composition = import "../../library/composition.ncl" in
let cfg = import "../../library/network-cumulative-traffic.ncl" in
(std.record.remove "schema" prior) & {
  schema=(cfg.without ["fields","record_references"] prior.schema) & {
    fields=composition.fields {base=prior.schema.fields,cumulative=cumulative_component.fields},
    record_references=composition.fields {base=prior.schema.record_references,cumulative=cumulative_component.record_references},
  },
}
