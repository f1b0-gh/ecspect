# Source classification and activity guards are inherited explicitly.
let context = import "config_state_whois_configuration_assessment.ncl" in
{format_version=1,id="ocsf.config_state.authorizations.configuration_assessment",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/authorization-records.ncl"}
