# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "kernel_object_query_count_kernel_inventory.ncl" in
{format_version=1,id="ocsf.kernel_object_query.whois.kernel_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
