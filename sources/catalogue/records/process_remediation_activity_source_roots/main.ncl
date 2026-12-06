let donor = import "../../events/response/remediation/source-body.ncl" in
let roots = import "../../library/catalogue/remediation-source.ncl" in
{record = "process_remediation_activity_source_roots", schema = roots.select "process_remediation_activity" donor}
