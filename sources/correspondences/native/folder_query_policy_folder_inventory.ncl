# Preserve the independently qualified source routes.
let context=import "folder_query_authorizations_folder_inventory.ncl" in
{format_version=1,id="ocsf.folder_query.policy.folder_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
