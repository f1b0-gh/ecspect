# Preserve the independently qualified source routes.
let context=import "user_access_authorizations.ncl" in
{format_version=1,id="ocsf.user_access.policy",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
