let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.kernel_object_query.reported_control_decisions" (import "kernel_object_query_whois_kernel_inventory.ncl")
