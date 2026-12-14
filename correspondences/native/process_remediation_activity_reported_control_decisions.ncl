let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.process_remediation_activity.reported_control_decisions" (import "process_remediation_activity_whois.ncl")
