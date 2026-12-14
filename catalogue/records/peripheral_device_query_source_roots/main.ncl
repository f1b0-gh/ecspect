(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/peripheral_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "peripheral_device_query_source_roots", deprecated = true, schema = subjects.select "peripheral_device_query" (common.select "peripheral_device_query" body)}

)
