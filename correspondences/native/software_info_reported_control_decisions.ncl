let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.software_info.reported_control_decisions" (import "software_info_whois_software_inventory.ncl")
