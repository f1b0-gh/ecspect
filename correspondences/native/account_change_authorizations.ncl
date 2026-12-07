# Source classification and activity guards are inherited explicitly.
let context = import "account_change_whois.ncl" in
{format_version=1,id="ocsf.account_change.authorizations",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
