let body = import "../../events/endpoint/application/source-body.ncl" in
let roots = import "../../library/catalogue/application-source-roots.ncl" in
{record = "application_lifecycle_source_roots", schema = roots.select "application_lifecycle" body}
