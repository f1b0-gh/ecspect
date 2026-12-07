# Preserve the independently qualified source routes.
let context=import "network_file_activity_authorizations.ncl" in
{format_version=1,id="ocsf.network_file_activity.policy",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
