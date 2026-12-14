let before = import "before-target-user-memberships-main.ncl" in
let membership = import "../../../library/reported-target-user-membership.ncl" in
membership.extend_group_context before
