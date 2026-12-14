let name = import "actor-state-legacy-name.ncl" in
let original = std.array.at 0 name.rules in
let route = original.reference_route in
let application = std.array.at 0 route.links in
name & {
  id | force = "ocsf.network_connection_query.actor_application_uid",
  rules | force = [original & {
    source_value_field | force = "app_uid",
    target_path | force = "entity.target.id",
    reference_route = {
      links | force = [application & {scope = ["ecspect.context.role", "application"]}],
      owner_field | force = "id",
      identity | force = [{
        source_field = "app_name",
        links = [application & {
          binding | force = "actor_app_name_ref",
          reference | force = "app_name_ref",
          field = "name",
        }],
      }],
    },
    meaning | force = "Preserve the reported client application UID on the legacy application selected by the original actor, with independent exact application name evidence.",
  }],
}
