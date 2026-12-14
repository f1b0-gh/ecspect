let body = import "../../library/catalogue/discovery-bodies/configuration_inventory/main.ncl" in
let roots = import "../../library/catalogue/discovery-source/inventory-roots.ncl" in
{record = "config_state_source_roots", deprecated = true, schema = roots.select "config_state" body}
