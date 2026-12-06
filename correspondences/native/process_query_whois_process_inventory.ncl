# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "process_query_count_process_inventory.ncl" in
{format_version=1,id="ocsf.process_query.whois.process_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
