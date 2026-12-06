let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.peripheral_device_query.reported_control_decisions" (import "peripheral_device_query_whois_peripheral_inventory.ncl")
