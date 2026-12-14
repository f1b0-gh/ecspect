let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.network_remediation_activity.reported_control_decisions" (import "network_remediation_activity_whois.ncl")
