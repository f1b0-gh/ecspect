# Reuse the adjudicated class and activity selections for each State placement.
fun placement donor device_attachments => {
  format_version = 1,
  id = "ocsf.config_state.reported_device.%{placement}",
  source = donor.source,
  routes = donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_device",
    meaning = "Project supported facts of the reported Config State Device on the exact primary host observation, with separate Group and Pool roles and explicit unconverted members.",
    records.reported_config_state_device = {
      native_types = [
        "server", "desktop", "laptop", "tablet", "mobile", "virtual", "iot", "browser",
        "firewall", "switch", "hub", "router", "ids", "ips", "load_balancer",
      ],
      attachments = device_attachments,
      hardware = import "reported-config-state-hardware.ncl",
    },
  },
}
