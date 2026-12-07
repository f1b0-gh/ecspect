# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "evidence_info_count_live_evidence_source.ncl" in
{format_version=1,id="ocsf.evidence_info.whois.live_evidence_source",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
