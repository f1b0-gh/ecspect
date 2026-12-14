# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "folder_query_count_folder_inventory.ncl" in
{format_version=1,id="ocsf.folder_query.whois.folder_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
