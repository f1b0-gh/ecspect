# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "file_query_authorizations_file_inventory.ncl" in
{format_version=1,id="ocsf.file_query.firewall_rule.file_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
