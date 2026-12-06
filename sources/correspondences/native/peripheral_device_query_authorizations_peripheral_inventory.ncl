# Source classification and activity guards are inherited explicitly.
let context = import "peripheral_device_query_whois_peripheral_inventory.ncl" in
{format_version=1,id="ocsf.peripheral_device_query.authorizations.peripheral_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
