# Source classification and activity guards are inherited explicitly.
let context = import "user_query_whois_user_query_inventory.ncl" in
{format_version=1,id="ocsf.user_query.authorizations.user_query_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
