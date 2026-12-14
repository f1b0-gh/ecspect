# Source classification and activity guards are inherited explicitly.
let context = import "networks_query_whois_network_interface_inventory.ncl" in
{format_version=1,id="ocsf.networks_query.authorizations.network_interface_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
