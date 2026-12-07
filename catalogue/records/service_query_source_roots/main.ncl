(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/service_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "service_query_source_roots", deprecated = true, schema = subjects.select "service_query" (common.select "service_query" body)}

)
