# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "admin_group_query_count_admin_group_inventory.ncl" in
{format_version=1,id="ocsf.admin_group_query.whois.admin_group_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
