# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "device_config_state_change_count_device_security_state_change.ncl" in
{format_version=1,id="ocsf.device_config_state_change.whois.device_security_state_change",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
