fun seed declaration_id => {
  format_version = 1,
  id = declaration_id,
  source = seed.source,
  routes = seed.routes,
  rules = [{
    operation = "paired_integer_enumeration",
    source_field = "severity_id",
    source_label_field = "severity",
    target_path = "event.severity",
    target_label_path = "log.level",
    source_codes = [0,1,2,3,4,5,6,99],
    require_other_label = true,
    meaning = "Preserve the producer's OCSF numeric severity and its explicitly supplied label. Unknown (0) remains an observed ID. Other (99) requires a producer-specific label. Do not infer a label for an absent sibling, derive Syslog severity or overwrite independently supplied conflicting values.",
  }],
}
