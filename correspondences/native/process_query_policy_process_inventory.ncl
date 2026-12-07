# Preserve the independently qualified source routes.
let context=import "process_query_authorizations_process_inventory.ncl" in
{format_version=1,id="ocsf.process_query.policy.process_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
