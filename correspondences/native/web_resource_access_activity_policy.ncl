# Preserve the independently qualified source routes.
let context=import "web_resource_access_activity_authorizations.ncl" in
{format_version=1,id="ocsf.web_resource_access_activity.policy",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
