# Source classification and activity guards are inherited explicitly.
let context = import "win_registry_value_query_whois_registry_value_inventory.ncl" in
{format_version=1,id="ocsf.win_registry_value_query.authorizations.registry_value_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
