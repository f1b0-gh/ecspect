# Shared identity context family. Native roles come from generated, audited bindings.
let d = import "define.ncl" in
let c = import "composition.ncl" in
let bindings = import "bindings.ncl" in
let Limit = std.contract.from_predicate (fun n =>
  n == null || (std.is_number n && n >= 1 && n <= 1024 && std.number.floor n == n)) in
let make_role = d.define {
  role | std.contract.from_predicate (fun r => std.is_string r && std.record.has_field r bindings),
  phone_max_length | Limit,
} (fun p =>
  let b = std.record.get p.role bindings in
  let phone = {cardinality | std.contract.Equal "scalar" = "scalar"}
    & (if p.phone_max_length == null then {} else {max_length = p.phone_max_length}) in
  std.deep_seq b {
    fields = {"%{b.metadata}" = {fields = {
      phone_number = phone,
      forward_address = {cardinality | std.contract.Equal "scalar" = "scalar"},
    }}},
    dependent_any_of = {"%{b.metadata}" = b.requires},
  }
) in
{
  role = make_role,
  family = fun settings =>
    let views = std.array.map (fun name => make_role {role=name, phone_max_length=settings.phone_max_length})
      ["actor", "target", "effective"] in
    {
      fields = c.fields {
        actor = (std.array.at 0 views).fields,
        target = (std.array.at 1 views).fields,
        effective = (std.array.at 2 views).fields,
        membership = {"ecspect.target.user_group_permission_link" = {
          cardinality = "array", fields = {
            user_ref = c.required_scalar,
            group_ref = c.required_scalar,
            permission_refs = {cardinality="array", required=true},
          },
        }},
      },
      dependent_any_of = c.fields {
        actor = (std.array.at 0 views).dependent_any_of,
        target = (std.array.at 1 views).dependent_any_of,
        effective = (std.array.at 2 views).dependent_any_of,
      },
      record_links = {"ecspect.target.user_group_permission_link" = {
        user_ref = {root="user"},
        group_ref = {root="user.group", unique=true, within="user_ref"},
        permission_refs = {root="user.entity.attributes.permissions", value_type="string", within="user_ref"},
      }},
    },
}
