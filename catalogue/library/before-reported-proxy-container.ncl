let prior = import "before-reported-proxy-namespace-pid.ncl" in
let reported = import "reported-proxy-namespace-pid.ncl" in
let binding = import "../_experiment_fragments/experiment_node_4720.ncl" in
{schema = fun schema => reported.schema binding (prior.schema schema),
 entity_authority = prior.entity_authority,
 related_authority = fun definition => reported.authority (prior.related_authority definition)}
