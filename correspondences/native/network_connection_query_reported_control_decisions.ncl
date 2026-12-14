let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.network_connection_query.reported_control_decisions" (import "network_connection_query_whois_connection_state.ncl")
