(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/user_query_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "user_query_source_roots", deprecated = true, schema = subjects.select "user_query" (common.select "user_query" body)}

)
