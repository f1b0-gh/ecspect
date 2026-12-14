(import "../../library/query-native-owners.ncl") (
let body = import "../../library/catalogue/discovery-bodies/prefetch_evidence/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "windows_prefetch_query_source_roots", deprecated = true, schema = subjects.select "win/prefetch_query" (common.select "win/prefetch_query" body)}

)
