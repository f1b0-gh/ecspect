let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.application_error.reported_control_decisions" (import "application_error_whois.ncl")
