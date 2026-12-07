let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let before = import "before-target-user-memberships-main.ncl" in
let membership = import "../../../library/reported-target-user-membership.ncl" in
(std.record.remove "schema" before) & {schema = membership.extend_schema before.schema}

) in
let extend = import "../../../library/network-file-reported-message-context.ncl" in
extend previous

) in
let operation = import "../../../library/network-file-reported-context.ncl" in
operation.extend_identity_schema previous

) in
let extend = import "../../../library/reported-metadata-reporter.ncl" in
extend previous

) in
let extend = import "../../../library/reported-actor-device.ncl" in
extend true true previous

) in
let extend = import "../../../library/reported-identity-roles.ncl" in
extend ["iam_role","iam_roles","policies","policy","updated_role","user","users"] previous

) in
let extend = import "../../../library/reported-source-records.ncl" in
extend ["programmatic_credentials"] previous

) in
let extend = import "../../../library/reported-observations.ncl" in
extend ["auth_factors"] previous

) in
let extend = import "../../../library/reported-owned-objects.ncl" in
extend ["cloud","malware","metadata"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
