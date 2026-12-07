# Source classification and activity guards are inherited explicitly.
let context = import "file_query_whois_file_inventory.ncl" in
{format_version=1,id="ocsf.file_query.authorizations.file_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
