# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "networks_query_count_network_interface_inventory.ncl" in
{format_version=1,id="ocsf.networks_query.whois.network_interface_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
