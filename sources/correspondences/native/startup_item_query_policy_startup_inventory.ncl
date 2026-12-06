# Preserve the independently qualified source routes.
let context=import "startup_item_query_authorizations_startup_inventory.ncl" in
{format_version=1,id="ocsf.startup_item_query.policy.startup_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
