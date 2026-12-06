# Source classification and activity guards are inherited explicitly.
let context = import "security_finding_whois.ncl" in
{format_version=1,id="ocsf.security_finding.authorizations",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
