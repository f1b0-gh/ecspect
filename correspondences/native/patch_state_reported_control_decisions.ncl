let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.patch_state.reported_control_decisions" (import "patch_state_whois_patch_installation_event.ncl")
