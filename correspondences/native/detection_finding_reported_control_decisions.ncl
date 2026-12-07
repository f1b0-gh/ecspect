let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.detection_finding.reported_control_decisions" (import "detection_finding_whois.ncl")
