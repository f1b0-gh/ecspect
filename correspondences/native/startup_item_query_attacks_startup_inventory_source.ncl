let routing = import "startup_item_query_count_startup_inventory_source.ncl" in
let tree = import "email_activity_attacks.ncl" in
{format_version=1,id="ocsf.startup_item_query.attacks.startup_inventory_source",source=routing.source,routes=routing.routes,rules=[],source_owned_groups=tree.source_owned_groups}
