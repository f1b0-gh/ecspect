let ecspect_shared_0 = {cardinality="scalar_or_array",fields={id={},name={}}} in
# FTP selects existing LB bodies alongside the complete unclassified record.
let c = import "../../library/composition.ncl" in
let lb = import "../../events/network/network/network/load-balancers.ncl" in
let attempts = import "../../events/network/network/network/endpoints-connections.ncl" in
let related_component = import "../../library/catalogue/related-contexts.ncl" in
let endpoints = import "../../library/catalogue/endpoint-observations.ncl" in
let network_endpoints = import "../../events/network/network/network/endpoints.ncl" in
let endpoint = endpoints.fields."ecspect.target.endpoint_observation" in
# Only destination network endpoints may be owned by an exact attempt.
let owned_endpoint = endpoint & {
  required = true,
  min_items = 1,
  fields = {
    parent_connection_ref = network_endpoints.fields."ecspect.target.endpoint_observation".fields.parent_connection_ref,
  },
  variant = {cases = {source = {forbidden = ["parent_connection_ref"]}}},
  value_variants | force = std.array.map (fun rule => rule & {cases = {endpoint = {
    forbidden | force = std.array.concat rule.cases.endpoint.forbidden ["parent_connection_ref"],
  }}}) endpoint.value_variants,
} in
{
  "record" = "ftp_endpoint_source_context",
  "schema" = {
    "format_version" = 1,
    "fields" = c.fields {
      ftp = {
      "event.ecspect.ja4_fingerprints" = import "../../library/ja4-fingerprints.ncl",
      "event.ecspect.source_schema.classification.schema_class" = {
        "cardinality" = "scalar",
        "required" = true,
        "allowed_values" = ["ftp_activity"],
      },
      "ecspect.target.endpoint_observation" = owned_endpoint,
      "ecspect.target.event.src_endpoint_ref" = {
        "cardinality" = "scalar",
      },
      "ecspect.target.event.dst_endpoint_ref" = {
        "cardinality" = "scalar",
      },
      },
      load_balancer = lb.fields,
      endpoint_connections = attempts.fields,
      # Reference compilation is local to this schema. The full unclassified
      # record still validates these native occurrences and their other facts.
      load_balancer_targets = {
        "error.message" = {},
        "message" = {},
        "service.id" = {},
        "service.name" = {},
        "service.origin" = ecspect_shared_0,
        "service.target" = {cardinality = "scalar_or_array", fields = {id = {}, name = {cardinality = "scalar"}}},
        "host" = {fields = {
          id = {}, name = {},
          target = ecspect_shared_0,
        }},
        "observer.name" = {},
        "observer.serial_number" = {},
        "observer.ecspect.sensor.uid" = {cardinality = "array"},
        "related" = related_component.fields.related,
      },
    },
    record_references = c.fields {
      load_balancer = lb.record_references,
      endpoint_connections = attempts.record_references,
      endpoint_owner = {endpoint_connection_parent = network_endpoints.record_references.endpoint_connection_parent},
    },
    "any_of" = [
      ["ecspect.target.event.src_endpoint_ref"],
      ["ecspect.target.event.dst_endpoint_ref"],
    ],
  },
}
