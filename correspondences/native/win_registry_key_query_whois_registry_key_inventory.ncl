# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "win_registry_key_query_count_registry_key_inventory.ncl" in
{format_version=1,id="ocsf.win_registry_key_query.whois.registry_key_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
