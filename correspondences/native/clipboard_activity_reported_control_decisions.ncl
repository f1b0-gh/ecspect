let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.clipboard_activity.reported_control_decisions" (import "clipboard_activity_whois.ncl")
