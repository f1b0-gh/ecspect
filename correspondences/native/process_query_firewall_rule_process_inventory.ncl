# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "process_query_authorizations_process_inventory.ncl" in
{format_version=1,id="ocsf.process_query.firewall_rule.process_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
