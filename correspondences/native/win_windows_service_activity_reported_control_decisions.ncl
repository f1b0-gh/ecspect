let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.win/windows_service_activity.reported_control_decisions" (import "win_windows_service_activity_whois.ncl")
