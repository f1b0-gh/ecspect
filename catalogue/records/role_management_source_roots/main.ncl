let body = import "../../events/identity/managed_entity/source-body.ncl" in
let select = import "../../library/catalogue/reserved-activity-source.ncl" in
{record = "role_management_source_roots", schema = select.role_management body}
