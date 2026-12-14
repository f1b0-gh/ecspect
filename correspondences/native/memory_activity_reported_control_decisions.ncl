let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.memory_activity.reported_control_decisions" (import "memory_activity_whois.ncl")
