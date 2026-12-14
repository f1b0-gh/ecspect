let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.user_management.reported_control_decisions" (import "user_management_whois.ncl")
