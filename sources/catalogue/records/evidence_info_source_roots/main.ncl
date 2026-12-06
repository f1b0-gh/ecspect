let previous = (
(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/live_evidence/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let helper = import "../../library/catalogue/discovery-source/evidence.ncl" in
{record = "evidence_info_source_roots", schema = helper.select "evidence_info" (common.select "evidence_info" body)}

)

) in
let extend = import "../../library/reported-query-evidence.ncl" in
extend previous
