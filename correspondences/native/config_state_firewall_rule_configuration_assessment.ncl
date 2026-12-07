# Retain qualified source routes; this parent is a triggering firewall control.
let context = import "config_state_authorizations_configuration_assessment.ncl" in
{format_version=1,id="ocsf.config_state.firewall_rule.configuration_assessment",source=context.source,routes=context.routes,rules=[],fresh_records=import "../library/firewall-rule-records.ncl"}
