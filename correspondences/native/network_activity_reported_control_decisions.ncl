let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.network_activity.reported_control_decisions" (import "network_activity_count.ncl")
