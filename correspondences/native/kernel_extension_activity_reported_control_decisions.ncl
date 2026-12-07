let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.kernel_extension_activity.reported_control_decisions" (import "kernel_extension_activity_whois.ncl")
