let body = import "../../events/endpoint/kernel/source-body.ncl" in
let select = import "../../library/catalogue/reserved-activity-source.ncl" in
let device = import "../../library/catalogue/system-source-device.ncl" in
{record = "kernel_activity_source_roots", schema = select.kernel_activity device body}
