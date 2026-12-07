# The registered unit is one site with its optional zone; this declaration has no event route.
std.array.concat (import "standalone-objects.ncl") [{
  id = "ocsf.object.physical_site",
  source_object = "physical_site",
  record = "records/physical_site",
  object = "objects/extensions/physical_site",
  root = "ecspect.target.physical_site",
  fields = [
    "building", "floor", "name", "uid", "uid_numeric", "site_zone",
    "site_zone.name", "site_zone.uid", "site_zone.uid_numeric", "site_zone.type",
    "site_zone.type_id", "site_zone.is_armed",
  ],
}]
