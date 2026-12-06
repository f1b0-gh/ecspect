let body = import "../../events/identity/account_change/source-body.ncl" in
let select = import "../../library/catalogue/reserved-activity-source.ncl" in
{record = "user_management_source_roots", schema = select.user_management body}
