# Source publication requirement referencing the existing ECS field. It adds no
# ECSpect field definition. The process event already declares the other emitted
# fields; requiring the emitted schema version makes the storage shape complete.
{
  name = "sysmon_publication",
  requirements = {
    format_version = 1,
    domain = "endpoint",
    fields = {
      "ecs.version" = { type = "keyword", allowed_values = ["9.5.0"] },
    },
  },
}
