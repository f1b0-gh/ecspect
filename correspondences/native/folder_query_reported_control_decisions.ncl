let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.folder_query.reported_control_decisions" (import "folder_query_whois_folder_inventory.ncl")
