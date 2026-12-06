let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.script_activity.reported_control_decisions" (import "script_activity_whois.ncl")
