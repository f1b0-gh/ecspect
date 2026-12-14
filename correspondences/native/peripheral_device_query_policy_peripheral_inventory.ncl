# Preserve the independently qualified source routes.
let context=import "peripheral_device_query_authorizations_peripheral_inventory.ncl" in
{format_version=1,id="ocsf.peripheral_device_query.policy.peripheral_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
