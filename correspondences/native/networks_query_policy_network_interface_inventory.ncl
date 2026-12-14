# Preserve the independently qualified source routes.
let context=import "networks_query_authorizations_network_interface_inventory.ncl" in
{format_version=1,id="ocsf.networks_query.policy.network_interface_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
