# Source classification and activity guards are inherited explicitly.
let context = import "job_query_whois_job_inventory.ncl" in
{format_version=1,id="ocsf.job_query.authorizations.job_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
