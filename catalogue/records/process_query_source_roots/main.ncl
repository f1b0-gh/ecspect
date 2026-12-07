(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/process_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "process_query_source_roots", deprecated = true, schema = subjects.select "process_query" (common.select "process_query" body)}

)
