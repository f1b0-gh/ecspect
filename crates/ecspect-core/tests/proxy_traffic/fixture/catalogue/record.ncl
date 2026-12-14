let prior = import "../../../cumulative_traffic/fixture/catalogue/record.ncl" in
(std.record.remove "schema" prior) & {
 schema=(std.record.remove "record_references" (std.record.remove "fields" prior.schema)) & {
  fields=prior.schema.fields & {
   "event.ecspect.proxy_traffic_observation"=std.record.get "event.ecspect.cumulative_traffic_observation" prior.schema.fields,
   "ecspect.target.event.proxy_traffic_ref"={cardinality="scalar"},
   "event.ecspect.related_proxy_event"={cardinality="array",fields={proxy_traffic_ref={cardinality="scalar",required=true}}},
  },
  record_references=prior.schema.record_references & {
   proxy_traffic_owner={source="ecspect.target.event.proxy_traffic_ref",target="event.ecspect.proxy_traffic_observation"},
   related_proxy_traffic_owner={source={root="event.ecspect.related_proxy_event",descend=[{field="proxy_traffic_ref"}]},target="event.ecspect.proxy_traffic_observation"},
  },
 },
}
