let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.data_security_finding.reported_control_decisions" (import "data_security_finding_whois.ncl")
