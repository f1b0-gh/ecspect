# Preserve the independently qualified source routes.
let context=import "user_query_authorizations_user_query_inventory.ncl" in
{format_version=1,id="ocsf.user_query.policy.user_query_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
