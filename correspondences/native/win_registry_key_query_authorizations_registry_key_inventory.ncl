# Source classification and activity guards are inherited explicitly.
let context = import "win_registry_key_query_whois_registry_key_inventory.ncl" in
{format_version=1,id="ocsf.win_registry_key_query.authorizations.registry_key_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
