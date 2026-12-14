(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/startup_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let helper = import "../../library/catalogue/discovery-source/startup-child.ncl" in
{record = "startup_item_query_source_roots", deprecated = true, schema = helper.complete_process (helper.query_result (helper.select (common.select "startup_item_query" body))) [helper.process_root]}

)
