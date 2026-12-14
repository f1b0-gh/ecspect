# Source classification and activity guards are inherited explicitly.
let context = import "folder_query_whois_folder_inventory.ncl" in
{format_version=1,id="ocsf.folder_query.authorizations.folder_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
