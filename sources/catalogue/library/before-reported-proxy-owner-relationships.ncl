let prior = import "before-reported-proxy-context-attachments.ncl" in
let context = import "proxy/reported-proxy-context-composed.ncl" in
{schema = fun schema => context.schema (prior.schema schema),
 entity_authority = prior.entity_authority,
 related_authority = fun original => context.relay_authority (prior.related_authority original)}
