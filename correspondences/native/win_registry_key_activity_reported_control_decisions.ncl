let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.win/registry_key_activity.reported_control_decisions" (import "win_registry_key_activity_whois.ncl")
