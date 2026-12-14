let donor = import "../../events/response/remediation/source-body.ncl" in
let roots = import "../../library/catalogue/remediation-source.ncl" in
{record = "remediation_activity_source_roots", schema = roots.select "remediation_activity" donor}
