let routing = import "network_connection_query_count_connection_state.ncl" in
let tree = import "email_activity_attacks.ncl" in
{format_version=1,id="ocsf.network_connection_query.attacks.connection_state",source=routing.source,routes=routing.routes,rules=[],source_owned_groups=tree.source_owned_groups}
