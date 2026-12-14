let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.ftp_activity.reported_control_decisions" (import "ftp_activity_whois.ncl")
