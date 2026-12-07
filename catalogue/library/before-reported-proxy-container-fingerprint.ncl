let prior = import "before-reported-proxy-image-path.ncl" in
let reported = import "reported-proxy-container-image-path.ncl" in
{schema = fun schema => reported.schema (prior.schema schema),
 entity_authority = prior.entity_authority,
 related_authority = prior.related_authority}
