# Source classification and activity guards are inherited explicitly.
let context = import "session_query_whois_session_inventory.ncl" in
{format_version=1,id="ocsf.session_query.authorizations.session_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
