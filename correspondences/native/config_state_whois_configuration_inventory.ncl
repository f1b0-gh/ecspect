# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "config_state_count_configuration_inventory.ncl" in
{format_version=1,id="ocsf.config_state.whois.configuration_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
