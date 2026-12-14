let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let before = import "before-target-user-memberships-main.ncl" in
let membership = import "../../../library/reported-target-user-membership.ncl" in
(std.record.remove "schema" before) & {schema = membership.extend_schema before.schema}

) in
let extend = import "../../../library/reported-identity-roles.ncl" in
extend ["group","groups","iam_roles"] previous

) in
let extend = import "../../../library/reported-source-records.ncl" in
extend ["certificate","logon_process","service","session"] previous

) in
let extend = import "../../../library/reported-observations.ncl" in
extend ["auth_factors"] previous

) in
let extend = import "../../../library/reported-source-associations.ncl" in
extend ["iam_roles"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
