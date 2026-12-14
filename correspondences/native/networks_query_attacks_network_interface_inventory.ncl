let routing = import "networks_query_count_network_interface_inventory.ncl" in
let tree = import "email_activity_attacks.ncl" in
{format_version=1,id="ocsf.networks_query.attacks.network_interface_inventory",source=routing.source,routes=routing.routes,rules=[],source_owned_groups=tree.source_owned_groups}
