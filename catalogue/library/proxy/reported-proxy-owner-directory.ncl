# Reuse the LDAP field projection and constrain its identifiers to the reporting relay.
let ldap = import "finding-assignee/directory-projection.ncl" in
let user_role = "reported_proxy_owner" in
let binding_name = fun entry =>
  let leaf = std.array.last (std.string.split "." entry.target) in
  "reported_proxy_owner_%{leaf}" in
let guard = {
  kind = "source_ancestor_reference",
  depth = 0,
  field = "parent_ref",
  target_field = "user",
} in
{
  owner_references = std.array.map (fun entry =>
    (std.record.remove "binding" entry) & {binding = binding_name entry}
  ) ldap.owner_references,
  remaining = ["manager"],
  schema = fun original =>
    let before = original.record_references in
    let links = std.array.fold_left (fun built entry =>
      let existing = std.record.get entry.binding before in
      built & {"%{binding_name entry}" = {
        source = existing.source & {variant = user_role},
        target = existing.target & {variant = "proxy_address"},
        within = guard,
      }}
    ) {} ldap.owner_references in
    (std.record.remove "record_references" original) & {record_references = before & links},
}
