let routing = import "file_query_count_file_inventory.ncl" in
let tree = import "email_activity_attacks.ncl" in
{format_version=1,id="ocsf.file_query.attacks.file_inventory",source=routing.source,routes=routing.routes,rules=[],source_owned_groups=tree.source_owned_groups}
