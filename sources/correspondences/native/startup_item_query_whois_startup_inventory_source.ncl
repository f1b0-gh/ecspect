# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "startup_item_query_count_startup_inventory_source.ncl" in
{format_version=1,id="ocsf.startup_item_query.whois.startup_inventory_source",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
