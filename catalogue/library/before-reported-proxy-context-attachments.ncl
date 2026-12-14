let prior = import "before-reported-proxy-container-tags.ncl" in
let reported = import "reported-proxy-container-tags.ncl" in
let donor = import "catalogue/container-observations.ncl" in
let rules = donor.fields."ecspect.target.container_observation".fields.tags in
{schema = fun schema => reported.schema rules (prior.schema schema),
 entity_authority = prior.entity_authority,
 related_authority = prior.related_authority}
