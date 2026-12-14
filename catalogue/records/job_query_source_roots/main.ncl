(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/job_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "job_query_source_roots", deprecated = true, schema = subjects.select "job_query" (common.select "job_query" body)}

)
