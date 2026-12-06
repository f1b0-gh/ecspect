# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "job_query_count_job_inventory.ncl" in
{format_version=1,id="ocsf.job_query.whois.job_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
