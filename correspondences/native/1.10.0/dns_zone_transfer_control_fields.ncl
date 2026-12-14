let build = import "dns-zone-route.ncl" in
let risk = import "../../library/finding-risk-alert.ncl" in
build "control_fields" ["profiles/network/event_aggregation", "profiles/network/event_result"] (
  (import "dns_activity_reported_control_decisions.ncl").rules
  @ (import "dns_activity_reported_severity.ncl").rules
  @ (import "dns_activity_security_confidence.ncl").rules
  @ (risk (import "dns_activity_status.ncl") "ocsf.dns_zone_transfer_activity.control_fields").rules
  @ std.array.filter
      (fun rule => rule.source_field == "risk_details" || rule.source_field == "risk_score")
      (import "compliance_finding_reported_risk_assessment.ncl").rules
  @ (import "dns_activity_status.ncl").rules
  @ (import "dns_activity_reported_status_code.ncl").rules
)
