let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.rdp_activity.reported_control_decisions" (import "rdp_activity_whois.ncl")
