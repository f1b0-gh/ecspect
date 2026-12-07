let body = import "../../events/identity/managed_entity/source-body.ncl" in
let select = import "../../library/catalogue/reserved-activity-source.ncl" in
{record = "entity_management_source_roots", schema = select.select "entity_management" body}
