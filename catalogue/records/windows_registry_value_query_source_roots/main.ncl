let previous = (
(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/registry_value_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "windows_registry_value_query_source_roots", deprecated = true, schema = subjects.select "win/registry_value_query" (common.select "win/registry_value_query" body)}

)

) in
let extend = import "../../library/reported-actor-device.ncl" in
extend true true previous
