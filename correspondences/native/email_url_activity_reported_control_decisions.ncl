let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.email_url_activity.reported_control_decisions" (import "email_url_activity_whois.ncl")
