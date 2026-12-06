let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.entity_management.reported_control_decisions" (import "entity_management_whois.ncl")
