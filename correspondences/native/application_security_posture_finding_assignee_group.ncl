# Preserve the existing independent classification/activity guards.
let context = import "application_security_posture_finding_whois.ncl" in
{format_version=1,id="ocsf.application_security_posture_finding.assignee_group",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/assignee-group-records.ncl"}
