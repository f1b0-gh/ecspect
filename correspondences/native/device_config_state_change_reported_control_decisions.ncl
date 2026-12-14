let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.device_config_state_change.reported_control_decisions" (import "device_config_state_change_whois_device_security_state_change.ncl")
