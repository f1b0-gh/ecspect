# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "peripheral_device_query_authorizations_peripheral_inventory.ncl" in
{format_version=1,id="ocsf.peripheral_device_query.firewall_rule.peripheral_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
