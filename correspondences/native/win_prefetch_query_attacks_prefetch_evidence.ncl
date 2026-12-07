let routing = import "win_prefetch_query_count_prefetch_evidence.ncl" in
let tree = import "email_activity_attacks.ncl" in
{format_version=1,id="ocsf.win_prefetch_query.attacks.prefetch_evidence",source=routing.source,routes=routing.routes,rules=[],source_owned_groups=tree.source_owned_groups}
