let finding = import "../finding_source_roots/main.ncl" in
let selected = import "../../library/catalogue/reserved-activity-source.ncl" in
{record = "detection_finding_evidence_endpoint_source_roots", schema = selected.select "detection_finding" finding.schema}
