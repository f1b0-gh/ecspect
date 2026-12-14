# Preserve the independently qualified source routes.
let context=import "file_query_authorizations_file_inventory.ncl" in
{format_version=1,id="ocsf.file_query.policy.file_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
