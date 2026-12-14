let body = import "../../events/endpoint/event_log/source-body.ncl" in
let common = import "../../library/catalogue/reserved-activity-source.ncl" in
let selected = common.select "event_log_actvity" body in
{record = "event_log_actvity_source_roots", schema = selected}
