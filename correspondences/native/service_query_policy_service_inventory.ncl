# Preserve the independently qualified source routes.
let context=import "service_query_authorizations_service_inventory.ncl" in
{format_version=1,id="ocsf.service_query.policy.service_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
