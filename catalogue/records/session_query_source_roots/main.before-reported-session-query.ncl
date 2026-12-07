(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/session_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "session_query_source_roots", deprecated = true, schema = subjects.select "session_query" (common.select "session_query" body)}

)
