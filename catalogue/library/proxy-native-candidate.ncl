# Private admission candidate. The two legs share shape and field types.
let proxy = import "proxy-reference-candidate.ncl" in
let c = import "composition.ncl" in
let ecs = import "../../reference/ecs/9.5.0.ncl" in
let principal_object = import "../objects/extensions/connection_observation/main.ncl" in
let principal_session = import "../objects/extensions/connection_observation_session/main.ncl" in
let carrier_fields = ["direction", "transport", "iana_number", "type", "community_id"] in
let rebase = fun field => (std.record.remove "path" field) & {
  path = std.string.replace "ecspect.target.connection_observation" proxy.observation field.path,
} in
let proxy_observation = (std.record.remove "name" (std.record.remove "instantiated_as"
  (std.record.remove "fields" principal_object))) & {
  name = "proxy_connection_observation",
  instantiated_as = "proxy_connection_observation",
  fields = std.array.map rebase principal_object.fields @ [{
    path = "%{proxy.observation}.proxy_ref",
    type = "keyword",
    description = "Reference to the related proxy server reported for this connection segment.",
  }],
} in
let proxy_session = (std.record.remove "name" (std.record.remove "within"
  (std.record.remove "fields" principal_session))) & {
  name = "proxy_connection_observation_session",
  within = ["proxy_connection_observation"],
  fields = std.array.map rebase principal_session.fields,
} in
let proxy_network = {
  name = "proxy_connection_network",
  instantiated_as = "proxy_connection_network",
  roles = ["target"],
  state_graph = false,
  fields = std.array.map (fun leaf =>
    let definition = std.record.get "network.%{leaf}" ecs.fields in {
      path = "%{proxy.carrier}.%{leaf}",
      type = definition.kind,
      allowed_values = definition.values,
    }) carrier_fields,
} in
let network_shape = {
  cardinality = "scalar",
  fields = std.array.fold_left (fun fields leaf => fields & {"%{leaf}" = {cardinality = "scalar"}})
    {} carrier_fields,
} in
{
  observation = proxy_observation,
  session = proxy_session,
  network = proxy_network,
  extend_entity_context = fun object => (std.record.remove "fields" object) & {
    fields = std.array.map (fun field =>
      if field.path == "entity.target.ecspect.context.role" then
        (std.record.remove "allowed_values" field) & {
          allowed_values = field.allowed_values @ ["proxy_connection", "proxy_session"],
        }
      else field) object.fields,
  },
  extend = fun schema =>
    let target_shape = schema.fields."entity.target" in
    let role_schema = target_shape.variant in
    let additions = {
      proxy_connection = role_schema.cases.connection,
      proxy_session = role_schema.cases.session,
    } in
    let observation_shape = std.record.get proxy.observation proxy.fields in
    let observation_fields = {
      "%{proxy.observation}" = (std.record.remove "fields" observation_shape) & {
        fields = c.fields {shared = observation_shape.fields, server = {proxy_ref = {cardinality = "scalar"}}},
      },
    } in
    let server_binding = {
      proxy_connection_server = {
        source = {root = proxy.observation, descend = [{field = "proxy_ref"}]},
        target = {root = "related", variant = "proxy_address"},
      },
    } in
    (std.record.remove "fields" (std.record.remove "record_references" schema)) & {
      fields = c.fields {
        retained = std.record.remove "entity.target" schema.fields,
        observations = observation_fields,
        network = {"%{proxy.carrier}" = network_shape},
        target = {"entity.target" = (std.record.remove "variant" target_shape) & {
          variant = (std.record.remove "cases" role_schema) & {
            cases = c.fields {previous = role_schema.cases, additions_for_proxy = additions},
          },
        }},
      },
      record_references = c.fields {
        previous = schema.record_references,
        proxy_bindings = proxy.record_references,
        reported_server = server_binding,
      },
    },
}
