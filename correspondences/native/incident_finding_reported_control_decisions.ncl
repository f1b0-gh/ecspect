let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.incident_finding.reported_control_decisions" (import "incident_finding_whois.ncl")
