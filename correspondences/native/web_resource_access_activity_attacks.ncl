let routing = import "web_resource_access_activity_count.ncl" in
let tree = import "email_activity_attacks.ncl" in
{format_version=1,id="ocsf.web_resource_access_activity.attacks",source=routing.source,routes=routing.routes,rules=[],source_owned_groups=tree.source_owned_groups}
