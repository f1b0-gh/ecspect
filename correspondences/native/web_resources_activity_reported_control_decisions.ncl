let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.web_resources_activity.reported_control_decisions" (import "web_resources_activity_whois.ncl")
