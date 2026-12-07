# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "admin_group_query_authorizations_admin_group_inventory.ncl" in
{format_version=1,id="ocsf.admin_group_query.firewall_rule.admin_group_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
