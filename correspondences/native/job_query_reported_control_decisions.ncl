let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.job_query.reported_control_decisions" (import "job_query_whois_job_inventory.ncl")
