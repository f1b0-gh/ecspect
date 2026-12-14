let prior = import "before-reported-proxy-owner-relationships.ncl" in
let reported = import "proxy/reported-proxy-owner-relationships.ncl" in
let named = import "proxy/reported-proxy-native-endpoint-name.ncl" in
let manager = import "proxy/reported-proxy-manager-layout.ncl" in
let value_scope = import "proxy/reported-proxy-manager-value-scope.ncl" in
{schema = fun schema => value_scope.schema (manager.schema (reported.schema (named.schema (prior.schema schema)))),
 entity_authority = fun original => reported.entity_authority (prior.entity_authority original),
 related_authority = fun original => named.authority (prior.related_authority original)}
