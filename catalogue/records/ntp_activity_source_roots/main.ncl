let body = import "../../events/network/network/source-body.ncl" in
let common = import "../../library/catalogue/reserved-activity-source.ncl" in
let roots = import "../../library/catalogue/reserved-network-source.ncl" in
let selected = common.select "ntp_activity" body in
{record = "ntp_activity_source_roots", schema = roots.ntp (roots.endpoints selected)}
