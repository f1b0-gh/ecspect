let prior = import "before-proxy-network-context.ncl" in
let context = import "reported-proxy-network-context.ncl" in
let host = import "../objects/extensions/host_observation/main.ncl" in
{schema = fun schema => context.schema (prior.schema schema),
 entity_authority = prior.entity_authority,
 related_authority = fun definition => context.authority host (prior.related_authority definition)}
