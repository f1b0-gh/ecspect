let body = import "../../library/catalogue/discovery-bodies/osint_inventory/main.ncl" in
let roots = import "../../library/catalogue/discovery-source/inventory-roots.ncl" in
{record = "osint_inventory_info_source_roots", schema = roots.select "osint_inventory_info" body}
