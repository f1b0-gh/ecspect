let prior = import "before-reported-proxy-container.ncl" in
let reported = import "reported-proxy-container-ownership.ncl" in
{schema = fun schema => reported.schema (prior.schema schema),
 entity_authority = prior.entity_authority,
 related_authority = fun definition => reported.related_authority (prior.related_authority definition)}
