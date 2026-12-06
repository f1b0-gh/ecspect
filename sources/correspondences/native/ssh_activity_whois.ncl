# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "ssh_activity_count.ncl" in
{format_version=1,id="ocsf.ssh_activity.whois",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
