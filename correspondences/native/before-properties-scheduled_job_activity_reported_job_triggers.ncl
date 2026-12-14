let times = import "reported-job-trigger-times.ncl" in
let context = import "reported-job-list-context.ncl" in
times (context (import "before-times-scheduled_job_activity_reported_job_triggers.ncl"))
