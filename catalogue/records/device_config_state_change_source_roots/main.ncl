let body = import "../../library/catalogue/discovery-bodies/device_security_state_change/main.ncl" in
let roots = import "../../library/catalogue/discovery-source/inventory-roots.ncl" in
{record = "device_config_state_change_source_roots", schema = roots.select "device_config_state_change" body}
