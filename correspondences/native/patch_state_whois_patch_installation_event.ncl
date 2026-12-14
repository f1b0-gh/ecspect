# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "patch_state_count_patch_installation_event.ncl" in
{format_version=1,id="ocsf.patch_state.whois.patch_installation_event",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}
