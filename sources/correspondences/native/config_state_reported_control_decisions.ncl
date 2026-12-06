let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.config_state.reported_control_decisions" (import "config_state_whois_configuration_assessment.ncl")
