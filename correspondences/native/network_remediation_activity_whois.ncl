# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "network_remediation_activity_count.ncl" in
{format_version=1,id="ocsf.network_remediation_activity.whois",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
