# Source classification and activity guards are inherited explicitly.
let context = import "service_query_whois_service_inventory.ncl" in
{format_version=1,id="ocsf.service_query.authorizations.service_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
