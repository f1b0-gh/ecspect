let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.file_remediation_activity.reported_control_decisions" (import "file_remediation_activity_whois.ncl")
