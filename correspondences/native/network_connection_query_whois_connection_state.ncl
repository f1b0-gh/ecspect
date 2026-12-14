# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "network_connection_query_count_connection_state.ncl" in
{format_version=1,id="ocsf.network_connection_query.whois.connection_state",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
