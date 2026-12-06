# The relay binding selects one interface; address and host references share the native related fields.
let donor = import "dhcp_activity_peer_endpoints.ncl" in
let port_rules = import "reported-interface-open-ports.ncl" in
let type_label = import "reported-interface-type-label.ncl" in
let source_meta = "ecspect.network_interface.source" in
let bind = fun target => fun leaf => fun binding => {
  value = target,
  reference = "%{source_meta}.%{leaf}",
  native_binding = binding,
} in
{
  source = donor.source,
  routes = donor.routes,
  source_owner = {path = ["relay"], object = "network_interface"},
  target_owner = {
    reference = "event.ecspect.dhcp.relay_ref",
    native_binding = "dhcp_relay",
    collection = "entity.target",
    variant = "network_interface",
  },
  identity = {
    uid = bind "id" "uid_ref" "network_interface_uid_ref",
    name = bind "name" "name_ref" "network_interface_name_ref",
    ip = bind "related.ip" "ip_ref" "source_network_interface_ip",
    hostname = bind "related.hosts" "hostname_ref" "source_network_interface_hostname",
    mac.target = "ecspect.network_interface.mac",
    uid_numeric = {target = "raw.uid_numeric", requires = ["uid"]},
    any_of = ["uid", "name", "ip", "hostname", "mac"],
  },
  values = {
    namespace.target = "ecspect.network_interface.namespace",
    subnet_prefix = {
      signed_long = "ecspect.network_interface.subnet_prefix",
      exact_decimal = "ecspect.network_interface.subnet_prefix_decimal",
    },
    type = (bind "sub_type" "type_label_ref" "network_interface_type_label_ref") & {
      separate_label = type_label.field,
    },
    type_id = (bind "sub_type" "type_kind_ref" "network_interface_type_kind_ref") & {
      known = {"1" = "wired", "2" = "wireless", "3" = "mobile", "4" = "tunnel"},
      unresolved = {target = "%{source_meta}.type_unmapped_code", values = [0,99], requires_label_for = [99]},
    },
  },
  ports = {
    source = port_rules.source,
    source_object = port_rules.source_object,
    target = "ecspect.network_interface.open_ports",
    fields = port_rules.observed,
  },
}
