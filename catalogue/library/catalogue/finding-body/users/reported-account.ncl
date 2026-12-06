# Prototype for an account reported with an assigned user observation.
let scalar = {cardinality = "scalar"} in
let array = {cardinality = "array"} in
{
  layout = "reported",
  native_types = {
    uid = "keyword",
    name = "keyword",
    numeric_uid = "long",
    type_code = "long",
    type_label = "keyword",
    disabled = "boolean",
    locked = "boolean",
    on_premises_sync_enabled = "boolean",
    labels = "keyword",
    "tags.key" = "keyword",
    "tags.value" = "keyword",
    "tags.values" = "keyword",
  },
  case = {
    fields = {
      uid = scalar,
      name = scalar,
      numeric_uid = scalar,
      type_code = scalar,
      type_label = scalar,
      disabled = scalar,
      locked = scalar,
      on_premises_sync_enabled = scalar,
      labels = array,
      tags = array & {
        fields = {
          key = scalar & {required = true},
          value = scalar,
          values = array,
        },
        any_of = [["value"], ["values"]],
      },
    },
    any_of = [["uid"], ["name"]],
    dependent_any_of = {numeric_uid = [["uid"]]},
    forbidden = ["organization_ref", "cloud_account_ref", "cloud_project_ref"],
  },
  source_fields = {
    uid = "uid",
    name = "name",
    uid_numeric = "numeric_uid",
    type_id = "type_code",
    type = "type_label",
    is_disabled = "disabled",
    is_locked = "locked",
    is_on_premises_sync_enabled = "on_premises_sync_enabled",
    labels = "labels",
    tags = "tags",
  },
}
