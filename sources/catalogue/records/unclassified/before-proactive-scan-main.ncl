# The unclassified record retains the primary-job binding. Admit its existing
# scalar reference leaf without restoring the rest of the legacy job fields.
let record = import "before-primary-job-file-main.ncl" in
let jobs = import "../../events/endpoint/scheduled_job/jobs.ncl" in
let reference = "ecspect.target.job.file_ref" in
(std.record.remove "schema" record) & {
  schema = (std.record.remove "fields" record.schema) & {
    fields = record.schema.fields & {
      "%{reference}" = jobs.fields."%{reference}",
    },
  },
}
