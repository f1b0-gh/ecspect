# Source classification and activity guards are inherited explicitly.
let context = import "user_access_whois.ncl" in
{format_version=1,id="ocsf.user_access.authorizations",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
