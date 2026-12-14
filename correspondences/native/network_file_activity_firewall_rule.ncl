# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "network_file_activity_authorizations.ncl" in
{format_version=1,id="ocsf.network_file_activity.firewall_rule",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
