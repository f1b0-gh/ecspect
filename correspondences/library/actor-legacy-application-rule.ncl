# Keep the selected actor and application proof identical across source classes.
fun seed prototype identifier =>
{
  format_version = prototype.format_version,
  id = identifier,
  source = seed.source,
  routes = seed.routes,
  rules = prototype.rules,
}
