# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "event_log_actvity_count.ncl" in
{format_version=1,id="ocsf.event_log_actvity.whois",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
