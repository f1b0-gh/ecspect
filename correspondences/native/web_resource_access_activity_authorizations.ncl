# Source classification and activity guards are inherited explicitly.
let context = import "web_resource_access_activity_whois.ncl" in
{format_version=1,id="ocsf.web_resource_access_activity.authorizations",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
