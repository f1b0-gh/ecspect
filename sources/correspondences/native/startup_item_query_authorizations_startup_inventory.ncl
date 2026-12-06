# Source classification and activity guards are inherited explicitly.
let context = import "startup_item_query_whois_startup_inventory.ncl" in
{format_version=1,id="ocsf.startup_item_query.authorizations.startup_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
