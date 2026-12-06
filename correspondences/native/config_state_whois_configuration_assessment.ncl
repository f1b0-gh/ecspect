# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "config_state_count_configuration_assessment.ncl" in
{format_version=1,id="ocsf.config_state.whois.configuration_assessment",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
