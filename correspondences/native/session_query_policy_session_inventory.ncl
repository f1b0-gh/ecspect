# Preserve the independently qualified source routes.
let context=import "session_query_authorizations_session_inventory.ncl" in
{format_version=1,id="ocsf.session_query.policy.session_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
