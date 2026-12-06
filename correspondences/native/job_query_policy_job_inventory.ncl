# Preserve the independently qualified source routes.
let context=import "job_query_authorizations_job_inventory.ncl" in
{format_version=1,id="ocsf.job_query.policy.job_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
