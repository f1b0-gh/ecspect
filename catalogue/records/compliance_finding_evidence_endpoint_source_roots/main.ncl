let finding = import "../finding_source_roots/main.ncl" in
let selected = import "../../library/catalogue/reserved-activity-source.ncl" in
{record = "compliance_finding_evidence_endpoint_source_roots", schema = selected.select "compliance_finding" finding.schema}
