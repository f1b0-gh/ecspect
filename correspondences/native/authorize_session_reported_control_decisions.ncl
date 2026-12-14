let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.authorize_session.reported_control_decisions" (import "authorize_session_whois.ncl")
