# The supplied declaration provides the class pin and qualified finding routes.
fun donor => {
  format_version = donor.format_version,
  id = "ocsf.%{donor.source.class}.primary_finding_tags",
  source = donor.source,
  routes = donor.routes,
  rules = [],
  anchored_record_groups = [{
    id = "primary_finding_tags",
    source_path = "finding_info",
    source_object = "finding_info",
    source_identity = "uid",
    source_collection = "tags",
    source_record = "key_value_object",
    anchor = "event.ecspect.finding_tags",
    identity_link = {
      binding = "primary_finding_tags_owner",
      reference = "finding_ref",
      owner = "entity",
    },
    identity_owner_field = "id",
    collection_on_anchor = true,
    target_collection = "tags",
    fields = [
      {source = "name", target = "key"},
      {source = "value", target = "value"},
      {source = "values", target = "values", source_encoding = {kind = "text_array"}},
    ],
    meaning = "Retain the primary finding's ordered tags and duplicate entries. Write to the original tags carrier only after its finding reference resolves to an entity whose ID equals the source finding UID.",
  }],
}
