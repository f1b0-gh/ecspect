let project = import "reported-job-action-trigger.ncl" in
let donor = import "scheduled_job_activity_job_file.ncl" in
project donor "trigger"
