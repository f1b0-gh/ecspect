let binding = fun leaf => {
  mode = "value_exact",
  source = {
    root = "event.ecspect.identity_configuration",
    variant = "scim",
    descend = [{field = leaf}],
  },
} in
{
  record_json_text.scim_group_schema_exact = binding "group_schema_json",
  record_json_text.scim_user_schema_exact = binding "user_schema_json",
}
