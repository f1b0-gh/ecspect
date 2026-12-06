let body = import "../../events/data/content/source-body.ncl" in
let roots = import "../../library/catalogue/application-source-roots.ncl" in
{record = "web_resources_activity_source_roots", schema = roots.select "web_resources_activity" body}
