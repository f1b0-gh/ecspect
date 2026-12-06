let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.tunnel_activity.reported_control_decisions" (import "tunnel_activity_whois.ncl")
