# Source-owned raw slots; these are not additions to the native ECS namespace.
{
  format_version = 1,
  raw_children = { "entity.target.raw" = ["long", "object", "json"] },
  raw_slots = {
    "entity.raw.uid_numeric" = "long",
    "entity.raw.evidence" = "json",
    "entity.raw.supporting_data" = "json",
    "entity.target.raw.uid" = "keyword",
    "entity.target.raw.uid_alt" = "keyword",
    "cloud.target.entity.raw.uid_alt" = "keyword",
    "entity.raw.uid" = "keyword",
    "entity.raw.uid_alt" = "keyword",
    "entity.raw.uuid" = "keyword",
    "entity.raw.credential_uid" = "keyword",
    "cloud.target.entity.raw.uid_numeric" = "long",
    "service.entity.raw.uid_alt" = "keyword",
    "service.entity.raw.data" = "json",
    "service.origin.entity.raw.uid_alt" = "keyword",
    "service.origin.entity.raw.data" = "json",
    "service.target.entity.raw.uid_alt" = "keyword",
    "service.target.entity.raw.data" = "json",
  },
}
