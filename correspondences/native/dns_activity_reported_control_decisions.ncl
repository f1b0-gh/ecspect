let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.dns_activity.reported_control_decisions" (import "dns_activity_whois.ncl")
