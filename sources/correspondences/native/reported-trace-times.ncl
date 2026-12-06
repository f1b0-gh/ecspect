# Preserve the original trace's timestamps on its own native occurrence.
fun donor =>
let owner = "trace.ecspect.context" in
let pair = fun name => {
  operation = "object_preserved_timestamp_pair",
  association_id = "trace_%{name}_time",
  source_field = "trace",
  source_descend = [],
  source_object = "trace",
  source_value_field = "%{name}_time",
  source_datetime_field = "%{name}_time_dt",
  target_path = "%{owner}.%{name}_time",
  target_datetime_path = "%{owner}.%{name}_time_dt",
  target_object = "objects/extensions/trace_context",
  reference_route = {
    source_identity = "selected_object",
    anchor = owner,
    links = [],
    owner_field = "%{name}_time",
    identity = [{
      source_field = "uid",
      links = [{
        binding = "trace_context_identity",
        reference = "id_ref",
        owner = "trace",
        field = "id",
        scope = null,
      }],
    }],
  },
  meaning = "Keep each supplied representation of the trace %{name} instant, using the original context's bound Trace UID as independent evidence of the destination occurrence.",
} in
{
  format_version = donor.format_version,
  id = "ocsf.%{donor.source.class}.reported_trace_times",
  source = donor.source,
  routes = donor.routes,
  rules = [pair "start", pair "end"],
}
