# Preserve the independently qualified source routes.
let context=import "module_query_authorizations_module_inventory.ncl" in
{format_version=1,id="ocsf.module_query.policy.module_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
