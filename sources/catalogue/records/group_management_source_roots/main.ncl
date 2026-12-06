let body = import "../../events/identity/group_change/source-body.ncl" in
let select = import "../../library/catalogue/reserved-activity-source.ncl" in
{record = "group_management_source_roots", schema = select.select "group_management" body}
