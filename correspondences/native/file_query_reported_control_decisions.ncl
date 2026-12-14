let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.file_query.reported_control_decisions" (import "file_query_whois_file_inventory.ncl")
