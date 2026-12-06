(import "../../library/datastore-query-native.ncl") (
let body = import "../../events/data/datastore/source-body.ncl" in
let roots = import "../../library/catalogue/application-source-roots.ncl" in
{record = "datastore_activity_source_roots", schema = roots.select "datastore_activity" body}

)
