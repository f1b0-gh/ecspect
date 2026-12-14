let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.email_file_activity.reported_control_decisions" (import "email_file_activity_whois.ncl")
