let body = import "../../events/identity/authentication/source-body.ncl" in
let select = import "../../library/catalogue/reserved-activity-source.ncl" in
{record = "authentication_source_roots", schema = select.authentication body}
