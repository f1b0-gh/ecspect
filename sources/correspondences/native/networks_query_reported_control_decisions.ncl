let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.networks_query.reported_control_decisions" (import "networks_query_whois_network_interface_inventory.ncl")
