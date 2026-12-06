let prior = (import "main.before-reported-analysis.ncl") in
(std.record.remove "schema" prior) & {
  schema = (import "../../../library/finding-reported-analysis-target.ncl").schema prior.schema,
}
