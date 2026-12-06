# The reserved SSH source can report a HASSH occurrence without a network peer.
let body = import "../../events/network/network/source-body.ncl" in
let common = import "../../library/catalogue/reserved-activity-source.ncl" in
let selected = common.select "ssh_activity" body in
let network_layout = selected.variant in
# A reported fingerprint is the witness on this record. Keep endpoint
# validation when an endpoint is supplied.
let endpoint_optional = (std.record.remove "untagged" network_layout) & {
  untagged = std.record.remove "any_of" network_layout.untagged,
} in
{
  record = "ssh_hassh_source",
  schema = (std.record.remove "variant" selected) & {
    variant = endpoint_optional,
    any_of = [["event.ecspect.hassh_client.fingerprint.value"], ["event.ecspect.hassh_server.fingerprint.value"]],
  },
}
