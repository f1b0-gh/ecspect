let body = import "../../events/cloud/api_activity/source-body.ncl" in
let roots = import "../../library/catalogue/application-source-roots.ncl" in
{record = "api_activity_source_roots", schema = roots.select "api_activity" body}
