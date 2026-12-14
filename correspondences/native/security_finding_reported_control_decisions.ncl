let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.security_finding.reported_control_decisions" (import "security_finding_whois.ncl")
