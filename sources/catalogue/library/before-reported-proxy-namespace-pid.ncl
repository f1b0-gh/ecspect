let prior = import "before-reported-proxy-fingerprints.ncl" in
let reported = import "reported-proxy-fingerprint-ownership.ncl" in
{schema = fun schema => reported.schema (prior.schema schema),
 entity_authority = prior.entity_authority,
 related_authority = prior.related_authority}
