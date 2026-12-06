let base = import "../unclassified/main.ncl" in
let extend = import "../../library/reported-job-subject-owner.ncl" in
let metadata = import "../../objects/extensions/job_metadata/main.ncl" in
let declared = extend base.schema in
let role = declared.variant in
let untagged = role.untagged in
let owner = "ecspect.target.job" in
let observed = std.array.map (fun field => field.path) (std.array.filter (fun field =>
  std.string.is_match "^ecspect[.]target[.]job[.]" field.path
  && !std.string.is_match "^ecspect[.]target[.]job[.]reported[.]" field.path
) metadata.fields) in
let reported_only = (std.record.remove "forbidden" untagged) & {
  forbidden = (std.array.filter (fun path => path != owner) untagged.forbidden) @ observed,
  fields."%{owner}" = {
    cardinality = "scalar",
    any_of = [["reported"]],
    fields.reported = declared.fields."ecspect.target.job.reported",
  },
} in
{
  record = "reported_job_source_context",
  deprecated = true,
  schema = (std.record.remove "variant" declared) & {
    variant = (std.record.remove "untagged" role) & {untagged = reported_only},
  },
}
