# Keep the relay role on the DHCP event and the interface fields on the typed owner.
let path_root = "event.ecspect.dhcp" in
let key = "relay_ref" in
let field = "%{path_root}.%{key}" in
let put = fun name => fun value => fun record =>
  (if std.record.has_field name record then std.record.remove name record else record) &
  {"%{name}" = value}
in
let binding = {
  dhcp_relay = {
    source = {root = path_root, descend = [{field = key}]},
    target = {root = "entity.target", variant = "network_interface"},
  },
} in
let schema = fun require_dhcp => fun donor =>
  let context = donor.fields."%{path_root}" in
  let context_fields = context.fields & {"%{key}" = {cardinality = "scalar", min_length = 1}} in
  let extended = put "fields" (put path_root (put "fields" context_fields context) donor.fields) donor in
  let related = put "record_references" (extended.record_references & binding) extended in
  if require_dhcp then
    put "if_present" (related.if_present & {
      "%{field}" = {fields.network = {
        cardinality = "scalar",
        required = true,
        fields.protocol = {cardinality = "scalar", required = true, allowed_values = ["dhcp"]},
      }},
    }) related
  else related
in
{
  event = schema true,
  reserved = schema false,
  metadata = fun donor => put "fields" (donor.fields @ [{path = field, type = "keyword"}]) donor,
}
