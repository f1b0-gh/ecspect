# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "account_change_count.ncl" in
{format_version=1,id="ocsf.account_change.whois",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
