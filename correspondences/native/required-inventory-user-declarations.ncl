# The reported subject and its independent Account use existing native carriers.
let identity = import "required-inventory-user-identity.ncl" in
let seeds = import "required-inventory-user-routes.ncl" in
let writer = {
  id = "reported_inventory_user",
  meaning = "Retain the source-reported User and its Account identities in their own slots, and refer to that exact inventory subject. Preserve unrelated existing User occurrences.",
  records = {
    source_path = ["user"],
    source_object = "user",
    require_source = true,
    target_collection = "user",
    fields = [],
    linked_records = [],
    scope = identity.scope,
    root_reference = identity.subject_reference,
    untagged_selectors = ["ecspect.identity.display_layout"],
    identity_layout = {uid = identity.uid, name = identity.name, account = identity.account},
  },
} in
std.array.map (fun seed => seed & {rules = [], fresh_records = writer}) seeds
