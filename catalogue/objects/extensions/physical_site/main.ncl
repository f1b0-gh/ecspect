let field = fun name kind => { path = "ecspect.target.physical_site.%{name}", type = kind } in
{
  name = "physical_site", instantiated_as = "physical_site", roles = ["target"],
  fields = [
    field "building" "keyword", field "floor" "keyword", field "name" "keyword",
    field "uid" "keyword", field "uid_numeric" "long",
    field "site_zone.name" "keyword", field "site_zone.uid" "keyword",
    field "site_zone.uid_numeric" "long", field "site_zone.type" "keyword",
    field "site_zone.type_id" "long", field "site_zone.is_armed" "boolean",
  ],
}
