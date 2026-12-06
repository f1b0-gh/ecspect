let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.application_security_posture_finding.reported_control_decisions" (import "application_security_posture_finding_whois.ncl")
