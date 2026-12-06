let body = import "../../library/catalogue/discovery-bodies/cloud_resource_inventory/main.ncl" in
let roots = import "../../library/catalogue/discovery-source/inventory-roots.ncl" in
{record = "cloud_resources_inventory_info_source_roots", schema = roots.select "cloud_resources_inventory_info" body}
