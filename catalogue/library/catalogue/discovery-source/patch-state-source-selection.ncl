# Validate Patch State OS evidence on the Device selected by the event.
fun state =>
  let body = state.schema in
  (std.record.remove "name" (std.record.remove "schema" state)) & {
    name = "%{state.name}_source_device",
    schema = (std.record.remove "any_of" body) & {
      fields."ecspect.target.event.host_observation_ref" = {required = true},
      record_references.event_host_observation.requires = ["source_context"],
    },
  }
