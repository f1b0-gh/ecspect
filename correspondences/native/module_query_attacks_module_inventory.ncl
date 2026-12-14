let routing = import "module_query_count_module_inventory.ncl" in
let tree = import "email_activity_attacks.ncl" in
{format_version=1,id="ocsf.module_query.attacks.module_inventory",source=routing.source,routes=routing.routes,rules=[],source_owned_groups=tree.source_owned_groups}
