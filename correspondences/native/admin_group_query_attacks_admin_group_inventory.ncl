let routing = import "admin_group_query_count_admin_group_inventory.ncl" in
let tree = import "email_activity_attacks.ncl" in
{format_version=1,id="ocsf.admin_group_query.attacks.admin_group_inventory",source=routing.source,routes=routing.routes,rules=[],source_owned_groups=tree.source_owned_groups}
