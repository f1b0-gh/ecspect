let body = import "../../events/data/content/source-body.ncl" in
let roots = import "../../library/catalogue/application-source-roots.ncl" in
{record = "file_hosting_source_roots", schema = roots.select "file_hosting" body}
