let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.dhcp_activity.reported_control_decisions" (import "dhcp_activity_whois.ncl")
