let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.base_event.reported_control_decisions" (import "base_event_whois.ncl")
