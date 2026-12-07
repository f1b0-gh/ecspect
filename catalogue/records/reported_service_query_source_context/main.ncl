# The source carries a service subject. A tracing-service association remains
# independently qualified by the original context.
let owners = import "../../library/query-native-owners.ncl" in
let body = import "../../library/catalogue/discovery-bodies/service_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
owners {
  record = "reported_service_query_source_context",
  deprecated = true,
  schema = common.select "service_query" body,
}
