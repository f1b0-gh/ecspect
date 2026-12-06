let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.smb_activity.reported_control_decisions" (import "smb_activity_whois.ncl")
