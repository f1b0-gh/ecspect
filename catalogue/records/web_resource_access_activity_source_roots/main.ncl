let body = import "../../events/data/content/source-body.ncl" in
let roots = import "../../library/catalogue/application-source-roots.ncl" in
{record = "web_resource_access_activity_source_roots", deprecated = true, schema = roots.select "web_resource_access_activity" body}
