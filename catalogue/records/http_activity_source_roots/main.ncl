let body = import "../../events/network/http/source-body.ncl" in
let common = import "../../library/catalogue/reserved-activity-source.ncl" in
let selected = common.select "http_activity" body in
{record = "http_activity_source_roots", schema = selected}
