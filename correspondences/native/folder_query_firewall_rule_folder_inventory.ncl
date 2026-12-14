# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "folder_query_authorizations_folder_inventory.ncl" in
{format_version=1,id="ocsf.folder_query.firewall_rule.folder_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
