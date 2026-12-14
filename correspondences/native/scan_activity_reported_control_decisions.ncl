let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.scan_activity.reported_control_decisions" (import "scan_activity_whois.ncl")
