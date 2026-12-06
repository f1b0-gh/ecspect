let routing = import "process_query_count_process_inventory.ncl" in
let tree = import "email_activity_attacks.ncl" in
{format_version=1,id="ocsf.process_query.attacks.process_inventory",source=routing.source,routes=routing.routes,rules=[],source_owned_groups=tree.source_owned_groups}
