let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.ssh_activity.reported_control_decisions" (import "ssh_activity_whois.ncl")
