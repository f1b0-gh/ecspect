let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.group_management.reported_control_decisions" (import "group_management_whois.ncl")
