# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "win_prefetch_query_count_prefetch_evidence.ncl" in
{format_version=1,id="ocsf.win_prefetch_query.whois.prefetch_evidence",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
