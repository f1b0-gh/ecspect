let reported = import "reported-iam-privilege-info-owner.ncl" in
let identity = import "reported-iam-analysis-identity.ncl" in
let csv_authority = import "reported-iam-accessor-csv.ncl" in
{
  format_version = 1,
  id = "ocsf.iam_analysis_finding.reported_privilege_info",
  source = reported.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target | force = route.target & {
        definition | force = "records/iam_privilege_unclassified",
      },
    } else route
  ) reported.routes,
  rules = [],
  fresh_records = {
    id = "reported_iam_privilege_info",
    meaning = "Attach reported privileges to their established IAM analysis capabilities.",
    records.reported_iam_privilege_info = {
      source_path = reported.source_path,
      owner = reported.owner,
      privilege = reported.privilege,
      analysis_identity = identity,
      crosswalk = csv_authority,
      accessors = true,
    },
  },
}
