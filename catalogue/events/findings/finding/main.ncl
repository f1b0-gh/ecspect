let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let prior = import "before-reported-vulnerabilities.ncl" in
(std.record.remove "schema" prior) & {
  schema = (import "../../../library/reported-vulnerability-schema.ncl") prior.schema,
}

) in
let extend = import "../../../library/reported-databucket-relationships.ncl" in
extend previous

) in
let extend = import "../../../library/reported-security-finding-context.ncl" in
extend previous

) in
let extend = import "../../../library/reported-identity-roles.ncl" in
extend ["user"] previous

) in
let extend = import "../../../library/reported-source-details.ncl" in
extend ["database","vendor_attributes"] previous

) in
let extend = import "../../../library/reported-source-records.ncl" in
extend ["application","applications","compliance","finding","finding_info","table","vulnerabilities"] previous

) in
let extend = import "../../../library/reported-scalar-fields.ncl" in
extend ["security_finding"] previous

) in
let extend = import "../../../library/reported-observations.ncl" in
extend ["data_security","identity_activity_metrics"] previous

) in
let extend = import "../../../library/reported-class-codes.ncl" in
extend ["security_finding"] previous

) in
let extend = import "../../../library/reported-owned-objects.ncl" in
extend ["file"] previous

) in
let extend = import "../../../library/reported-source-associations.ncl" in
extend ["access_analysis_result","notes","permission_analysis_results","vulnerabilities"] previous

) in
let extend = import "../../../library/reported-evidence-context.ncl" in
extend previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
let risk = import "../../../library/reported-finding-risk-score.ncl" in
std.record.remove "schema" previous & {schema = risk.extend (model.extend previous.schema)}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
