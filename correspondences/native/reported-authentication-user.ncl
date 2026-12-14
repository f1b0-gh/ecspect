let donor = import "authentication_count.ncl" in
{
  format_version = donor.format_version,
  id = "ocsf.authentication.reported_user",
  source = donor.source,
  routes = donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_authentication_user",
    meaning = "Construct the reported authentication subject from its producer ID and name. Report other source members by occurrence path.",
    records = {
      source_path = ["user"],
      source_object = "user",
      target_collection = "user",
      target_shape = "scalar",
      allow_flat_scalar_owner = true,
      require_source = true,
      source_presence = "validate_source",
      untagged_selectors = ["ecspect.identity.layout", "ecspect.identity.name_layout"],
      fields = [
        {source = "uid", target = "id"},
        {source = "name", target = "name"},
      ],
      linked_records = [],
    },
  },
}
