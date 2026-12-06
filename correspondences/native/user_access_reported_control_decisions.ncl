let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.user_access.reported_control_decisions" (import "user_access_whois.ncl")
