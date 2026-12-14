let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.api_activity.reported_control_decisions" (import "api_activity_whois.ncl")
