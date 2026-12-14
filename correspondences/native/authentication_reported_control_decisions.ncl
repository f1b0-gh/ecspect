let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.authentication.reported_control_decisions" (import "authentication_whois.ncl")
