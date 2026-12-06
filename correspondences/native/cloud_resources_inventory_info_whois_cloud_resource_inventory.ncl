# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "cloud_resources_inventory_info_count_cloud_resource_inventory.ncl" in
{format_version=1,id="ocsf.cloud_resources_inventory_info.whois.cloud_resource_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
