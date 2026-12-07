let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.remediation_activity.reported_control_decisions" (import "remediation_activity_whois.ncl")
