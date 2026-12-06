# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "user_query_authorizations_user_query_inventory.ncl" in
{format_version=1,id="ocsf.user_query.firewall_rule.user_query_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
