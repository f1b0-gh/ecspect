# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "file_query_count_file_inventory.ncl" in
{format_version=1,id="ocsf.file_query.whois.file_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
