# Admit the same rule.ruleset scalar that backs the classified benchmark links.
let classified = import "../../library/catalogue/discovery-bodies/configuration_assessment/classification-rules.ncl" in
let ruleset = classified.fields.rule.fields.ruleset in
fun record =>
  let rule = record.schema.fields.rule in
  record & {schema.fields.rule | force = rule & {fields.ruleset = ruleset}}
