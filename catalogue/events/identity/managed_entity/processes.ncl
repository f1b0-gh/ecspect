# processes; class-local source facts and source-owned constraints.
let body = (import "../../../_experiment_fragments/experiment_node_14147.ncl")

in
(import "../../../library/owned-user-identity-selection.ncl").extend body ["process_user", "parent_process_user"]
