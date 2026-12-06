let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.role_management.reported_control_decisions" (import "role_management_whois.ncl")
