# The deprecated result reports a benchmark evaluation, with an optional rule and remediation.
let assessment_decl = import "config_state_whois_configuration_assessment.ncl" in
let inventory_decl = import "config_state_whois_configuration_inventory.ncl" in
{
  source = assessment_decl.source,
  selections = {assessment = assessment_decl.routes, inventory = inventory_decl.routes},
  source_path = ["cis_benchmark_result"],
  owner = {
    root = "ecspect.target.benchmark_result",
    description = {source = "desc", target = "description"},
    name = {
      source = "name", collection = "rule", field = "ruleset", reference = "ruleset_ref",
    },
    ruleset_only = {
      layout = "ruleset_only",
      binding = "benchmark_ruleset_only_ruleset",
      requires_absent = "rule",
      rule_occurrence = "reported_ruleset",
    },
    with_rule = {
      layout = "with_rule",
      binding = "benchmark_with_rule_ruleset",
      rule = {
        source = "rule",
        reference = "rule_ref",
        binding = "benchmark_reported_rule",
        role = "generating_rule",
        witnesses = {uid = "id", name = "name"},
      },
    },
    remediation = {
      source = "remediation",
      reference = "remediation_ref",
      binding = "benchmark_remediation",
      root = "ecspect.target.remediation",
    },
  },
}
