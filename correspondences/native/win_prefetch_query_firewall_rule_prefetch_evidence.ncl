# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "win_prefetch_query_authorizations_prefetch_evidence.ncl" in
{format_version=1,id="ocsf.win_prefetch_query.firewall_rule.prefetch_evidence",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
