# Source classification and activity guards are inherited explicitly.
let context = import "win_prefetch_query_whois_prefetch_evidence.ncl" in
{format_version=1,id="ocsf.win_prefetch_query.authorizations.prefetch_evidence",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
