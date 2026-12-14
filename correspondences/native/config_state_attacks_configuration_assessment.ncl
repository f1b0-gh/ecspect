let routing = import "config_state_count_configuration_assessment.ncl" in
let tree = import "email_activity_attacks.ncl" in
{format_version=1,id="ocsf.config_state.attacks.configuration_assessment",source=routing.source,routes=routing.routes,rules=[],source_owned_groups=tree.source_owned_groups}
