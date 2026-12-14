(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/connection_state/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "network_connection_query_source_roots", deprecated = true, schema = subjects.select "network_connection_query" (common.select "network_connection_query" body)}

)
