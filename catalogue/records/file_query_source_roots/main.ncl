(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/file_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "file_query_source_roots", deprecated = true, schema = subjects.select "file_query" (common.select "file_query" body)}

)
