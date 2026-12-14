let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.win/prefetch_query.reported_control_decisions" (import "win_prefetch_query_whois_prefetch_evidence.ncl")
