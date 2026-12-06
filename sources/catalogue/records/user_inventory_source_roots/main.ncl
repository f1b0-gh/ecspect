let body = import "../../library/catalogue/discovery-bodies/user_inventory/main.ncl" in
let roots = import "../../library/catalogue/discovery-source/inventory-roots.ncl" in
let subjects = import "../../library/catalogue/discovery-source/query-subjects.ncl" in
{record = "user_inventory_source_roots", schema = subjects.select "user_query" (roots.select "user_inventory" body)}
