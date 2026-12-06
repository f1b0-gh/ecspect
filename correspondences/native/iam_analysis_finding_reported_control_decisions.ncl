let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.iam_analysis_finding.reported_control_decisions" (import "iam_analysis_finding_whois.ncl")
