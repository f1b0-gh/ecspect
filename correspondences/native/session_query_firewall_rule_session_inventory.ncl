# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "session_query_authorizations_session_inventory.ncl" in
{format_version=1,id="ocsf.session_query.firewall_rule.session_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
