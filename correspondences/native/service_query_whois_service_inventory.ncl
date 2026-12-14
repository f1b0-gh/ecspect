# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "service_query_count_service_inventory.ncl" in
{format_version=1,id="ocsf.service_query.whois.service_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
