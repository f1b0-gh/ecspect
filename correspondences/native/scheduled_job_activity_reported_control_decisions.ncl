let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.scheduled_job_activity.reported_control_decisions" (import "scheduled_job_activity_whois.ncl")
