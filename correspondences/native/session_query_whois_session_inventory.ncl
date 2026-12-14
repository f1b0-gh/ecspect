# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "session_query_count_session_inventory.ncl" in
{format_version=1,id="ocsf.session_query.whois.session_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
