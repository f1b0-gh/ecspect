# Preserve the independently qualified source routes.
let context=import "admin_group_query_authorizations_admin_group_inventory.ncl" in
{format_version=1,id="ocsf.admin_group_query.policy.admin_group_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
