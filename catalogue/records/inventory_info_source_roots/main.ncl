let body = import "../../library/catalogue/discovery-bodies/host_inventory/main.ncl" in
let roots = import "../../library/catalogue/discovery-source/inventory-roots.ncl" in
{record = "inventory_info_source_roots", schema = roots.select "inventory_info" body}
