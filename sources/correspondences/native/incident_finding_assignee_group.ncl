# Preserve the existing independent classification/activity guards.
let context = import "incident_finding_whois.ncl" in
{format_version=1,id="ocsf.incident_finding.assignee_group",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/assignee-group-records.ncl"}
