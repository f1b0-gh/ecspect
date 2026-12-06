let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.network_file_activity.reported_control_decisions" (import "network_file_activity_whois.ncl")
