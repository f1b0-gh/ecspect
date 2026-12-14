let body = import "../../events/identity/account_change/source-body.ncl" in
let select = import "../../library/catalogue/reserved-activity-source.ncl" in
{record = "account_change_source_roots", deprecated = true, schema = select.select "account_change" body}
