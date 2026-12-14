let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.file_activity.reported_control_decisions" (import "file_activity_whois.ncl")
