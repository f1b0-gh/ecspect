# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "networks_query_authorizations_network_interface_inventory.ncl" in
{format_version=1,id="ocsf.networks_query.firewall_rule.network_interface_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
