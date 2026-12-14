# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "module_query_authorizations_module_inventory.ncl" in
{format_version=1,id="ocsf.module_query.firewall_rule.module_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
