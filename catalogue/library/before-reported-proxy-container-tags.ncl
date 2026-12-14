let prior = import "before-reported-proxy-container-orchestrator.ncl" in
let reported = import "reported-proxy-container-orchestrator.ncl" in
{schema = fun schema => reported.schema (prior.schema schema),
 entity_authority = prior.entity_authority,
 related_authority = prior.related_authority}
