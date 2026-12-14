let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.module_activity.reported_control_decisions" (import "module_activity_whois.ncl")
