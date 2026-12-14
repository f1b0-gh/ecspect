let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.session_query.reported_control_decisions" (import "session_query_whois_session_inventory.ncl")
