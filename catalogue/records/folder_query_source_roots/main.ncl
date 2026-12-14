(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/folder_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "folder_query_source_roots", deprecated = true, schema = subjects.select "folder_query" (common.select "folder_query" body)}

)
