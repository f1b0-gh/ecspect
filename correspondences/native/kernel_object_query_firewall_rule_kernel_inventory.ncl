# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "kernel_object_query_authorizations_kernel_inventory.ncl" in
{format_version=1,id="ocsf.kernel_object_query.firewall_rule.kernel_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
