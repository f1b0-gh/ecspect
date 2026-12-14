let finding = import "../finding_source_roots/main.ncl" in
let selected = import "../../library/catalogue/reserved-activity-source.ncl" in
{record = "data_security_finding_peer_source_roots",
 schema = selected.select "data_security_finding" finding.schema}
