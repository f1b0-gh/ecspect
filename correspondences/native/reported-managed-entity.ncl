let donor = import "entity_management_count.ncl" in
let schema = import "../../catalogue/library/reported-managed-entity-schema.ncl" in
let root = fun field target required =>
  {
    source_path = [field],
    source_object = "managed_entity",
    target_collection = target,
    target_shape = "scalar",
    require_source = required,
    source_presence = "validate_source",
    identity = {kind = "separate", target = "uid", numeric_target = "numeric_uid", modeled_numeric = true},
    fields = [
      {source = "name", target = "name"},
      {source = "type", target = "type_label"},
      {source = "version", target = "version"},
      {source = "data", target = "data_json", source_encoding = {kind = "json_value", max_bytes = 65536, object_only = true}},
    ],
    integers = [{source = "type_id", target = "type_code", enum_codes = schema.type_codes}],
    linked_records = [],
  }
in
{
  format_version = donor.format_version,
  id = "ocsf.entity_management.reported_states",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/managed_entity_reported",
      context = [{path = "event.ecspect.source_schema.classification.schema_class", predicate = "text_equals", value = "entity_management"}],
    } else route
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_managed_entity_states",
    meaning = "Preserve the reported entity being acted upon, the deprecated actual result and the updated entity in distinct native roles. The reported update does not assert an outcome. Preserve exact identity, declared type, version and bounded object data. Report unsupported entity children by occurrence.",
    records.append = [
      root "entity" schema.original true,
      root "entity_result" schema.result false,
      root "updated_entity" schema.update false,
    ],
  },
}
