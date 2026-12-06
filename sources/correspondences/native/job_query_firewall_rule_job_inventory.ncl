# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "job_query_authorizations_job_inventory.ncl" in
{format_version=1,id="ocsf.job_query.firewall_rule.job_inventory",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
