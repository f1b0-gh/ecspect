# Retain all existing record user contexts; add the canonical note-owner role.
let original = import "../../../_experiment_fragments/experiment_node_42499.ncl" in
let common = (import "../../../library/process-source-complete.ncl").source_user_owner in
let tree = original.record_trees.source_user_occurrences in
(std.record.remove "record_trees" original) & {
  fields = { "event.ecspect.user_source_observation" = {
    variant = { cases = {
      note_owner = common.fields."event.ecspect.user_source_observation".variant.cases.note_owner,
    } },
  } },
  record_trees = (std.record.remove "source_user_occurrences" original.record_trees) & {
    source_user_occurrences =
      (std.record.remove "roots" (std.record.remove "nodes" tree)) & {
        nodes = (std.record.remove "variant" tree.nodes) & {
          variant = { cases = tree.nodes.variant.cases @ ["note_owner"] },
        },
        roots = tree.roots @ [{ source = {
          root = "event.ecspect.note_observation", descend = [{ field = "owner_ref" }],
        } }],
      },
  },
}
