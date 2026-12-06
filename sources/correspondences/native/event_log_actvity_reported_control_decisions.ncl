let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.event_log_actvity.reported_control_decisions" (import "event_log_actvity_whois.ncl")
