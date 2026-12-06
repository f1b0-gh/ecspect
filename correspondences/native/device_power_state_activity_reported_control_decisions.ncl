let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.device_power_state_activity.reported_control_decisions" (import "device_power_state_activity_whois.ncl")
