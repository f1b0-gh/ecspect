# Preserve the independently qualified source routes.
let context=import "win_registry_key_query_authorizations_registry_key_inventory.ncl" in
{format_version=1,id="ocsf.win_registry_key_query.policy.registry_key_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
