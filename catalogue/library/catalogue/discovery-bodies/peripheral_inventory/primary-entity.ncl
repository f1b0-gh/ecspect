{
  fields = {
    entity = {
      cardinality = "scalar",
      required = true,
      fields = {
        name = {cardinality = "scalar", required = true},
        id = {cardinality = "scalar"},
        "raw.uid_numeric" = {cardinality = "scalar", raw_type = "long"},
        "relationships.owns.entity.id" = {},
        "relationships.administers.entity.id" = {},
        "relationships.depends_on.entity.id" = {},
        "relationships.supervises.entity.id" = {},
      },
    },
  },
  dependent_any_of = {"entity.raw.uid_numeric" = [["entity.id"]]},
}
