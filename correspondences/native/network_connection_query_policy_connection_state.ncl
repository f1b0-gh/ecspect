# Preserve the independently qualified source routes.
let context=import "network_connection_query_authorizations_connection_state.ncl" in
{format_version=1,id="ocsf.network_connection_query.policy.connection_state",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
