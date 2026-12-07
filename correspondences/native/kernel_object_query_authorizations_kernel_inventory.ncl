# Source classification and activity guards are inherited explicitly.
let context = import "kernel_object_query_whois_kernel_inventory.ncl" in
{format_version=1,id="ocsf.kernel_object_query.authorizations.kernel_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
