# Preserve the independently qualified source routes.
let context=import "security_finding_authorizations.ncl" in
{format_version=1,id="ocsf.security_finding.policy",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
