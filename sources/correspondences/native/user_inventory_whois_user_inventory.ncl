# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "user_inventory_count_user_inventory.ncl" in
{format_version=1,id="ocsf.user_inventory.whois.user_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
