(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/network_interface_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "networks_query_source_roots", deprecated = true, schema = subjects.select "networks_query" (common.select "networks_query" body)}

)
