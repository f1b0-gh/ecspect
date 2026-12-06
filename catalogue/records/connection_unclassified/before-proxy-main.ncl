let prior = import "../unclassified/main.ncl" in
# Reuse the existing ECS network owner; relocate the three existing flat leaves
# into that owner without changing their constraints or declaring duplicate routes.
let network_carrier = (import "../../events/network/network/network/endpoints.ncl").fields.network in
let network_fields = network_carrier.fields & {
  application = prior.schema.fields."network.application",
  protocol = prior.schema.fields."network.protocol",
  "vlan.id" = prior.schema.fields."network.vlan.id",
} in
let retained_fields = std.record.remove "network.vlan.id"
  (std.record.remove "network.protocol" (std.record.remove "network.application" prior.schema.fields)) in
let selected = (std.record.remove "fields" prior.schema) & {fields = retained_fields & {
  network = (std.record.remove "fields" network_carrier) & {fields = network_fields},
}} in
(std.record.remove "schema" prior) & {
  schema = (import "../../library/network-connection-selection.ncl") selected,
}
