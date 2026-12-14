# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "user_access_authorizations.ncl" in
{format_version=1,id="ocsf.user_access.firewall_rule",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
