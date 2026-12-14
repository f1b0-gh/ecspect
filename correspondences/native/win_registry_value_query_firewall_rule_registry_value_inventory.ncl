# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "win_registry_value_query_authorizations_registry_value_inventory.ncl" in
{format_version=1,id="ocsf.win_registry_value_query.firewall_rule.registry_value_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
