# Native CSV rows for the legacy Config State benchmark transaction.
let declaration = import "reported-cis-benchmark-result-owner.ncl" in
let placement = declaration.owner in
let source = std.array.first declaration.source_path in
let row = fun member destination condition => {
  field = if member == "" then source else "%{source}.%{member}",
  target = destination,
  predicate = condition,
} in
let remediation = placement.remediation.root in
let rule = placement.with_rule.rule in
let identity = fun representation proof => {
  encoding = representation,
  layout = placement.with_rule.layout,
  role = rule.role,
  binding = rule.binding,
  witness = proof,
  selection = "unique_unchanged_rule_matching_all_reported_witnesses",
} in
{
  source = declaration.source,
  owner = declaration.owner,
  links = [
    "%{placement.root}.layout",
    "%{placement.root}.ruleset_ref",
    "%{placement.root}.rule_ref",
    "%{placement.root}.remediation_ref",
  ],
  rows = [
    row "" placement.root {
      encoding = "typed_benchmark_result",
      partial_object = true,
      layouts = [placement.ruleset_only.layout, placement.with_rule.layout],
      deprecated_in_favor_of = "compliance.checks",
      authority_leaves = ["%{placement.root}.layout", "%{placement.root}.description"],
    },
    row placement.name.source "%{placement.name.collection}.%{placement.name.field}" {
      encoding = "exact_reported_text",
      reference = placement.name.reference,
      layouts = {
        ruleset_only = placement.ruleset_only.binding,
        with_rule = placement.with_rule.binding,
      },
      with_rule_owner = "same_rule_as_rule_ref",
      ruleset_only_requires_absent = placement.ruleset_only.requires_absent,
    },
    row placement.description.source "%{placement.root}.%{placement.description.target}" {
      encoding = "exact_reported_text",
      preserve_empty = true,
    },
    row rule.source "%{placement.root}.%{rule.reference}" {
      encoding = "typed_rule_reference",
      partial_object = true,
      binding = rule.binding,
      role = rule.role,
    },
    row "%{rule.source}.uid" "rule.%{rule.witnesses.uid}" (
      identity "exact_rule_identity_witness" "scalar_or_producer_numeric_tuple_0"
    ),
    row "%{rule.source}.uid_numeric" "rule.%{rule.witnesses.uid}" (
      identity "exact_signed_long_witness" "producer_numeric_tuple_1" & {
        requires = "uid",
        target_representation = "decimal_keyword",
      }
    ),
    row "%{rule.source}.name" "rule.%{rule.witnesses.name}" (
      identity "exact_rule_identity_witness" "name"
    ),
    row placement.remediation.source "%{placement.root}.%{placement.remediation.reference}" {
      encoding = "typed_remediation_reference",
      partial_object = true,
      binding = placement.remediation.binding,
      owner = remediation,
    },
    row "remediation.desc" "%{remediation}.description" {
      encoding = "exact_reported_text",
    },
    row "remediation.references" "%{remediation}.references" {
      encoding = "ordered_reported_text_array",
      preserve_duplicates = true,
      preserve_empty = true,
    },
    row "remediation.kb_articles" "%{remediation}.reported_kb_article_values" {
      encoding = "ordered_reported_text_array",
      preserve_duplicates = true,
      preserve_empty = true,
      source_values_only = true,
    },
  ],
}
