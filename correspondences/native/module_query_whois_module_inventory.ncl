# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "module_query_count_module_inventory.ncl" in
{format_version=1,id="ocsf.module_query.whois.module_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
