# Bounded source declaration for the existing Sysmon process-access normalizer.
# It declares no globally complete host identity, target-process projection,
# source authentication or detection outcome. Those are not inferred here.
{
  format_version = 1,
  dataset = "detection.sysmon-process-access",
  catalogue_version = "V20261111",
  ecs_version = "9.5.0",
  roles_populated = [],
  selections = [{
    kind = "event",
    id = "process_access",
    class = "process",
    activity = "handle_open",
    profiles = [
      { domain = "endpoint", name = "host_identity" },
      { domain = "endpoint", name = "sysmon_publication" },
    ],
  }],
}
