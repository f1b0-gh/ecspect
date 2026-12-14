# Source classification and activity guards are inherited explicitly.
let context = import "admin_group_query_whois_admin_group_inventory.ncl" in
{format_version=1,id="ocsf.admin_group_query.authorizations.admin_group_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
