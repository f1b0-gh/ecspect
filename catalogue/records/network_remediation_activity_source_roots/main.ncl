let donor = import "../../events/response/remediation/source-body.ncl" in
let roots = import "../../library/catalogue/remediation-source.ncl" in
{record = "network_remediation_activity_source_roots", schema = roots.select "network_remediation_activity" donor}
