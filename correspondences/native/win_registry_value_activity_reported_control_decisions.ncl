let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.win/registry_value_activity.reported_control_decisions" (import "win_registry_value_activity_whois.ncl")
