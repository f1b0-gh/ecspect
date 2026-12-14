# Source classification and activity guards are inherited explicitly.
let context = import "network_file_activity_whois.ncl" in
{format_version=1,id="ocsf.network_file_activity.authorizations",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
