let graph = "event.ecspect.primary_finding_graph" in
let field = fun from into format => { source = from, target = into, encoding = format } in
let top = fun source target encoding =>
  field "finding_info.attack_graph.%{source}" "%{graph}.%{target}" encoding in
let node = fun source target encoding => top "nodes.%{source}" "nodes.%{target}" encoding in
let edge = fun source target encoding => top "edges.%{source}" "edges.%{target}" encoding in
{
  source = "finding_info.attack_graph",
  target = graph,
  owner = {
    source_identity = "finding_info.uid",
    native_identity = "entity.id",
    native_role = "entity.sub_type",
    binding = "primary_finding_graph_owner",
    native_reference = "%{graph}.finding_ref",
  },
  endpoints = {
    identity = "finding_info.attack_graph.nodes.uid",
    order = "source_node_order",
    target_identity = "%{graph}.nodes.key",
    target_scope = "%{graph}.nodes",
    ambiguous_or_absent = "refused",
  },
  fields = [
    field "finding_info.attack_graph" graph "object",
    top "uid" "identifier" "text",
    top "uid_numeric" "numeric_identifier" "signed_long",
    top "name" "label" "text",
    top "desc" "description" "text",
    top "type" "graph_type" "text",
    top "is_directed" "directed" "boolean",
    top "query_language" "query_language_label" "text",
    (top "query_language_id" "query_language" "known_vocabulary") & {
      values = {
        "1" = { caption = "Cypher", target = "cypher" },
        "2" = { caption = "GraphQL", target = "graphql" },
        "3" = { caption = "Gremlin", target = "gremlin" },
        "4" = { caption = "GQL", target = "gql" },
        "5" = { caption = "G-CORE", target = "g_core" },
        "6" = { caption = "PGQL", target = "pgql" },
        "7" = { caption = "SPARQL", target = "sparql" },
      },
    },
    (top "query_language_id" "unmapped_query_language_code" "unmapped_code") & {
      values = [0, 99],
      label_required = false,
    },
    top "nodes" "nodes" "ordered_objects",
    node "uid" "key" "text",
    node "name" "label" "text",
    node "desc" "description" "text",
    node "type" "node_class" "text",
    node "data" "data_json" "exact_json_value",
    top "edges" "edges" "ordered_objects",
    edge "uid" "identifier" "text",
    edge "uid_numeric" "numeric_identifier" "signed_long",
    edge "name" "label" "text",
    edge "source" "source_ref" "local_node_pointer",
    edge "target" "target_ref" "local_node_pointer",
    edge "relation" "relation_label" "text",
    edge "is_directed" "directed" "boolean",
    edge "data" "data_json" "exact_json_value",
  ],
}
