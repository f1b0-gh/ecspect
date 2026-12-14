# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "peripheral_device_query_count_peripheral_inventory.ncl" in
{format_version=1,id="ocsf.peripheral_device_query.whois.peripheral_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
