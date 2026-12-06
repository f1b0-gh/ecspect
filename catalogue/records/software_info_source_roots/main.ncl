let body = import "../../library/catalogue/discovery-bodies/software_inventory/main.ncl" in
let roots = import "../../library/catalogue/discovery-source/inventory-roots.ncl" in
{record = "software_info_source_roots", schema = roots.select "software_info" body}
