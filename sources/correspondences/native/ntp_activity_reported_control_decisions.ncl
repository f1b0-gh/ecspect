let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.ntp_activity.reported_control_decisions" (import "ntp_activity_whois.ncl")
