let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.kernel_activity.reported_control_decisions" (import "kernel_activity_whois.ncl")
