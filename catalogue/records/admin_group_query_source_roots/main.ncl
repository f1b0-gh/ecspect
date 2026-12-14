(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/admin_group_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "admin_group_query_source_roots", deprecated = true, schema = subjects.select "admin_group_query" (common.select "admin_group_query" body)}

)
