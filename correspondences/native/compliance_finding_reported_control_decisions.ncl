let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.compliance_finding.reported_control_decisions" (import "compliance_finding_whois.ncl")
