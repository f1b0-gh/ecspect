# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "data_security_finding_count.ncl" in
{format_version=1,id="ocsf.data_security_finding.whois",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
