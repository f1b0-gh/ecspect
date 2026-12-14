# Candidate for the connection State. Reuse the Record's legacy actor bindings.
let actors = import "../records/unclassified/actors.ncl" in
let donor = import "../records/unclassified/main.ncl" in
let actor_root = "event.ecspect.actor_observation" in
let legacy_fields = ["legacy_application_ref", "app_name_ref", "app_uid_ref"] in
let enable_legacy = fun case =>
  (std.record.remove "forbidden" case) & {
    forbidden = std.array.filter (fun field => !(std.array.elem field legacy_fields)) case.forbidden,
  }
in
fun schema =>
let actor = schema.fields."%{actor_root}" in
let process_scope = actor.variant in
let target = schema.fields."entity.target" in
let application = donor.schema.fields."entity.target".variant.cases.application in
let bindings = actors.record_references in
(std.record.remove "fields" schema) & {
  fields = (std.record.remove actor_root (std.record.remove "entity.target" schema.fields)) & {
    "%{actor_root}" = (std.record.remove "variant" actor) & {
      variant = (std.record.remove "cases" (std.record.remove "untagged" process_scope)) & {
        cases = std.record.map (fun _ => enable_legacy) process_scope.cases,
        untagged = enable_legacy process_scope.untagged,
      },
    },
    "entity.target" = target & {
      variant.cases.application = {
        fields = {id = application.fields.id, name = application.fields.name},
        any_of = application.any_of,
        forbidden = application.forbidden,
      },
    },
  },
  record_references = {
    actor_legacy_application_ref = bindings.actor_legacy_application_ref,
    actor_app_name_ref = bindings.actor_app_name_ref,
    actor_app_uid_ref = bindings.actor_app_uid_ref,
  },
}
