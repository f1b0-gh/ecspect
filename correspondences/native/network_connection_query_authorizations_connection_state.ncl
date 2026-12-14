# Source classification and activity guards are inherited explicitly.
let context = import "network_connection_query_whois_connection_state.ncl" in
{format_version=1,id="ocsf.network_connection_query.authorizations.connection_state",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
