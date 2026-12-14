let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.inventory_info.reported_control_decisions" (import "inventory_info_whois.ncl")
