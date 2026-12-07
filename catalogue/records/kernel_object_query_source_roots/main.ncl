(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/kernel_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "kernel_object_query_source_roots", deprecated = true, schema = subjects.select "kernel_object_query" (common.select "kernel_object_query" body)}

)
