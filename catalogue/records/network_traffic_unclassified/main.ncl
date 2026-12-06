let prior = import "../unclassified/main.ncl" in
let traffic_component = import "../../library/network-traffic-schema.ncl" in
let composition = import "../../library/composition.ncl" in
let counters = ["network.bytes", "network.packets", "source.bytes", "source.packets", "destination.bytes", "destination.packets"] in
let without = fun names value => std.array.fold_left
  (fun acc name => if std.record.has_field name acc then std.record.remove name acc else acc)
  value names in
# Preserve the base owner's cardinality and constraints; declare new counter
# leaves inside that owner. A flat key must not bypass an array boundary.
# The conversion's original-context identity checks still require scalar peers.
let with_counters = fun name =>
  let inherited = if std.record.has_field name prior.schema.fields
    then std.record.get name prior.schema.fields else {} in
  let inherited_fields = if std.record.has_field "fields" inherited then inherited.fields else {} in
  (without ["fields"] inherited) & {fields = inherited_fields & {
    bytes = std.record.get "%{name}.bytes" traffic_component.fields,
    packets = std.record.get "%{name}.packets" traffic_component.fields,
  }}
in
(std.record.remove "schema" prior) & {
  schema = (std.record.remove "fields" (std.record.remove "record_references" prior.schema)) & {
    fields = composition.fields {
      base = without (counters @ ["source", "destination", "network"]) prior.schema.fields,
      traffic = without counters traffic_component.fields,
      owners = {source = with_counters "source", destination = with_counters "destination", network = with_counters "network"},
    },
    record_references = composition.fields {
      base = prior.schema.record_references,
      traffic = traffic_component.record_references,
    },
  },
}
