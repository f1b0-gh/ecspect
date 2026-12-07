# Preserve the independently qualified source routes.
let context=import "kernel_object_query_authorizations_kernel_inventory.ncl" in
{format_version=1,id="ocsf.kernel_object_query.policy.kernel_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
