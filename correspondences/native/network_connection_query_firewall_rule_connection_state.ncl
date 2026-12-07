# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "network_connection_query_authorizations_connection_state.ncl" in
{format_version=1,id="ocsf.network_connection_query.firewall_rule.connection_state",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
