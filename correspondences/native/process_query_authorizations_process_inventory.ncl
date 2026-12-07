# Source classification and activity guards are inherited explicitly.
let context = import "process_query_whois_process_inventory.ncl" in
{format_version=1,id="ocsf.process_query.authorizations.process_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
