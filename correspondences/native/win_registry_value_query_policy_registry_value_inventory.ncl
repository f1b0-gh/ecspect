# Preserve the independently qualified source routes.
let context=import "win_registry_value_query_authorizations_registry_value_inventory.ncl" in
{format_version=1,id="ocsf.win_registry_value_query.policy.registry_value_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
