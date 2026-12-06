# Reuse the group fields while keeping manager memberships role-bound.
let base = import "group-membership-layout.ncl" in
let role = "related_manager_member_group" in
base & {
  group_role | force = role,
  reference = {
    source.variant | force = "related_manager",
    target.variant | force = role,
  },
}
