# Preserve the independently qualified source routes.
let context=import "win_prefetch_query_authorizations_prefetch_evidence.ncl" in
{format_version=1,id="ocsf.win_prefetch_query.policy.prefetch_evidence",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
