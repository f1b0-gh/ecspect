let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.peripheral_activity.reported_control_decisions" (import "peripheral_activity_whois.ncl")
