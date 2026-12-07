# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "web_resource_access_activity_authorizations.ncl" in
{format_version=1,id="ocsf.web_resource_access_activity.firewall_rule",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
