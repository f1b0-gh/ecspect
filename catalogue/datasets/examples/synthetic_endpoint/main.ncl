# Synthetic validation example, never an implicit deployment declaration.
# Only creation requires host identity. Ending keeps the class's own rules.
# The cloud record demonstrates a context alone, not a complete cloud source.
let select = import "../../../library/dataset-selections.ncl" in
{
  format_version = 1,
  dataset = "synthetic.endpoint",
  catalogue_version = "V20261111",
  ecs_version = "9.5.0",
  roles_populated = [],
  stale_after = "2027-01-31",
  selections = [
    select.event {
      id = "process_created",
      class = "process",
      activity = "create",
      profiles = [{ domain = "endpoint", name = "host_identity" }],
    },
    select.event {
      id = "process_ended",
      class = "process",
      activity = "terminate",
      profiles = [],
    },
    select.state { id = "host_inventory", name = "host_inventory" },
    select.record { id = "cloud_context", name = "cloud_source_context" },
  ],
}
