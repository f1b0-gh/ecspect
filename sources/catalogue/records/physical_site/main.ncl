# A standalone physical location, with its optional security zone on the same record.
let scalar = { cardinality = "scalar" } in
let identity = [["name"], ["uid"]] in
let numeric_companion = { uid_numeric = [["uid"]] } in
{
  record = "physical_site",
  schema = {
    format_version = 1,
    fields."ecspect.target.physical_site" = {
      cardinality = "scalar", required = true,
      any_of = identity, dependent_any_of = numeric_companion,
      fields = {
        name = scalar, uid = scalar, uid_numeric = scalar, building = scalar, floor = scalar,
        site_zone = {
          cardinality = "scalar", any_of = identity, dependent_any_of = numeric_companion,
          fields = {
            name = scalar, uid = scalar, uid_numeric = scalar, type = scalar,
            type_id = { cardinality = "scalar", allowed_values = [0, 1, 2, 3, 4, 5, 6, 99] },
            is_armed = scalar,
          },
        },
      },
    },
  },
}
