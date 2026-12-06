(import "reported-cis-benchmark-reserved-rule.ncl") (
# Admit the same benchmark fields and relations on the selected reserved record.
let prior = (
let previous = import "before-cis-benchmark-result.ncl" in
let with_image_path = (import "../../library/process-container-image-path-carrier.ncl") in
(std.record.remove "schema" previous) & {schema = with_image_path previous.schema}
) in
let benchmark = import "../../library/catalogue/discovery-bodies/configuration_assessment/findings/benchmarks.ncl" in
let remediation = import "../../library/catalogue/discovery-bodies/configuration_assessment/findings/remediation.ncl" in
let prior_schema = prior.schema in
let remediation_root = "ecspect.target.remediation" in
(std.record.remove "schema" prior) & {
  schema = (std.record.remove "record_references" (std.record.remove "fields" prior_schema)) & {
    fields = prior_schema.fields & benchmark.fields & {
      "%{remediation_root}" = remediation.fields."%{remediation_root}",
    },
    record_references = prior_schema.record_references & benchmark.record_references,
  },
}
)
