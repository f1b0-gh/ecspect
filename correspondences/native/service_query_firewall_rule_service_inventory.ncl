# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "service_query_authorizations_service_inventory.ncl" in
{format_version=1,id="ocsf.service_query.firewall_rule.service_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
