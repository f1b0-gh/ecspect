# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "evidence_info_count_live_evidence.ncl" in
{format_version=1,id="ocsf.evidence_info.whois.live_evidence",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
