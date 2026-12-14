let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.http_activity.reported_control_decisions" (import "http_activity_whois.ncl")
