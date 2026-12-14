# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "user_query_count_user_query_inventory.ncl" in
{format_version=1,id="ocsf.user_query.whois.user_query_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
