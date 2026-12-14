let body = import "../../library/catalogue/discovery-bodies/patch_installation_state/main.ncl" in
let roots = import "../../library/catalogue/discovery-source/inventory-roots.ncl" in
# The reserved record requires these facts on the referenced device observation.
# The State alternatives include Actor fields that do not witness that device.
{record = "patch_state_source_roots", schema = roots.select "patch_state" (std.record.remove "any_of" body)}
