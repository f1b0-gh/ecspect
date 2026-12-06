let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.cloud_resources_inventory_info.reported_control_decisions" (import "cloud_resources_inventory_info_whois_cloud_resource_inventory.ncl")
