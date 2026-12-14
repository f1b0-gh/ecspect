# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "startup_item_query_authorizations_startup_inventory_source.ncl" in
{format_version=1,id="ocsf.startup_item_query.firewall_rule.startup_inventory_source",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
