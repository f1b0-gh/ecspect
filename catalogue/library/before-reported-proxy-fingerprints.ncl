let prior = import "before-reported-proxy-type-context.ncl" in
let reported = import "reported-proxy-type-context.ncl" in
{schema = fun schema => reported.schema (prior.schema schema),
 entity_authority = prior.entity_authority,
 related_authority = fun definition => reported.authority (prior.related_authority definition)}
