let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.email_activity.reported_control_decisions" (import "email_activity_whois.ncl")
