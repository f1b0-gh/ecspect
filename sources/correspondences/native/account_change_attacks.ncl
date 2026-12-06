let routing = import "account_change_count.ncl" in
let tree = import "email_activity_attacks.ncl" in
{format_version=1,id="ocsf.account_change.attacks",source=routing.source,routes=routing.routes,rules=[],source_owned_groups=tree.source_owned_groups}
