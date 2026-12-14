# actors; class-local source facts and source-owned constraints.
let body = (import "../../../_experiment_fragments/experiment_node_13727.ncl")

in
(import "../../../library/owned-user-identity-selection.ncl").extend body ["actor_process_user"]
