# Source classification and activity guards are inherited explicitly.
let context = import "module_query_whois_module_inventory.ncl" in
{format_version=1,id="ocsf.module_query.authorizations.module_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
