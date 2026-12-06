# Reuse only the finding assignee role; retain every existing unclassified group branch.
let base = (import "../../_experiment_fragments/experiment_node_42343.ncl") in
let finding = import "../../library/catalogue/finding-body/groups.ncl" in
base & {fields.group.variant.cases.assignee_group = finding.fields.group.variant.cases.assignee_group}
