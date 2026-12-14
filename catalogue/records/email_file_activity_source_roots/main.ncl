let body = import "../../events/messaging/email/source-body.ncl" in
let common = import "../../library/catalogue/reserved-activity-source.ncl" in
let roots = import "../../library/catalogue/reserved-network-source.ncl" in
let selected = common.select "email_file_activity" body in
{record = "email_file_activity_source_roots", deprecated = true, schema = roots.email_child "file" selected}
