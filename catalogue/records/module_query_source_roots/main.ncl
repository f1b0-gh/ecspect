(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/module_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "module_query_source_roots", deprecated = true, schema = subjects.select "module_query" (common.select "module_query" body)}

)
