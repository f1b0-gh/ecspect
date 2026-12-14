let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.application_lifecycle.reported_control_decisions" (import "application_lifecycle_whois.ncl")
