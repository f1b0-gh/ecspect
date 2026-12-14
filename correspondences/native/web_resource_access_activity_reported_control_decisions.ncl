let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.web_resource_access_activity.reported_control_decisions" (import "web_resource_access_activity_whois.ncl")
