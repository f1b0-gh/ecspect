# Preserve the independently qualified source routes.
let context=import "config_state_authorizations_configuration_assessment.ncl" in
{format_version=1,id="ocsf.config_state.policy.configuration_assessment",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/policy-records.ncl"}
