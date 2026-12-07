let before = import "before-target-user-memberships-main.ncl" in
let membership = import "../../../library/reported-target-user-membership.ncl" in
(std.record.remove "schema" before) & {schema = membership.extend_schema before.schema}
