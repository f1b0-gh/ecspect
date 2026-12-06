# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "role_management_count.ncl" in
{format_version=1,id="ocsf.role_management.whois",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
