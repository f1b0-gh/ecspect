let base = import "../unclassified_finding/main.ncl" in
let prior_schema = base.schema in
let prior_entity = prior_schema.fields.entity in
{
  record = "reported_legacy_finding_source_context",
  deprecated = true,
  schema = (std.record.remove "fields" prior_schema) & {
    fields = (std.record.remove "entity.sub_type"
      (std.record.remove "entity" prior_schema.fields)) & {
      entity = (std.record.remove "fields" prior_entity) & {
        fields = prior_entity.fields & {
          sub_type = {cardinality = "scalar", allowed_values = ["security_finding"]},
        },
      },
    },
  },
}
