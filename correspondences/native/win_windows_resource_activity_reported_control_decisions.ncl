let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.win/windows_resource_activity.reported_control_decisions" (import "win_windows_resource_activity_whois.ncl")
