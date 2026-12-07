# Explicit selected source constraints; compose with the containing schema and its complete links.
# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let authorization_selection_component = import "authorization-selection.ncl" in
let permissions_component = import "permissions.ncl" in
let users_component = import "users.ncl" in
{
  "name" = "session_authorization_context",
  "classes" = ["session"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "identity",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    authorization_selection = authorization_selection_component.fields,
    permissions = permissions_component.fields,
    users = users_component.fields,
  },
  any_of = authorization_selection_component.any_of,
  record_references = authorization_selection_component.record_references,
}}
