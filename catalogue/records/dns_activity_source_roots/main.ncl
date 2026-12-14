let body = import "../../events/network/dns/source-body.ncl" in
let common = import "../../library/catalogue/reserved-activity-source.ncl" in
let roots = import "../../library/catalogue/reserved-network-source.ncl" in
let selected = common.select "dns_activity" body in
{record = "dns_activity_source_roots", schema = roots.endpoints selected}
