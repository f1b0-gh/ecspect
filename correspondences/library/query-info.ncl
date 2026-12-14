# The supplied native owner and its role must be independently justified.
# These projections verify all supplied identities; they never invent a rule,
# span, event action or target entity from SQL or an equal-looking name.
let anchor_path = "ecspect.target.query_info_observation" in
let object_id = "objects/extensions/query_info_observation" in
let link = fun binding_name identity_name =>
  let owner_path = if binding_name == "target_query" then "entity.target"
    else if binding_name == "generating_rule" then "rule"
    else if binding_name == "query_action" || identity_name == "name" then "event"
    else "span" in
  let member = if binding_name == "target_query" && identity_name == "uid_numeric" then "raw.uid_numeric"
    else if identity_name == "name" && owner_path == "event" then "action"
    else if identity_name == "name" then "name" else "id" in
  let suffix = if owner_path == "event" then "name" else "%{identity_name}_ref" in
  {
    binding = "query_info_%{binding_name}_%{suffix}",
    reference = "%{identity_name}_ref",
    owner = owner_path,
    field = member,
  }
in
fun seed source_record binding_name declaration_id =>
  let route_for = fun member => {
    source_identity = "selected_object",
    anchor = anchor_path,
    links = [],
    owner_field = member,
    identity = if binding_name == "query_action" then [
      { source_field = "name", links = [link binding_name "name"] },
    ] else [
      { source_field = "name", links = [link binding_name "name"] },
      { source_field = "uid", links = [link binding_name "uid"] },
    ],
  } & (if binding_name == "query_action" then {
    forbidden_source_fields = ["uid", "uid_numeric"],
  } else {
    uid_numeric_identity = {
      encoding = if binding_name == "target_query" then "number" else "long_decimal",
      links = [link binding_name "uid_numeric"],
    },
  }) in
  let common = fun source_leaf target_leaf => {
    association_id = target_leaf,
    source_field = "query_info",
    source_descend = [],
    source_object = "query_info",
    source_value_field = source_leaf,
    target_path = "%{anchor_path}.%{target_leaf}",
    target_object = object_id,
    witnesses = [],
    reference_route = route_for target_leaf,
  } in
  let text_rule = fun source_leaf target_leaf => common source_leaf target_leaf & {
    operation = "object_text",
    target_encoding = "scalar",
    target_validation = "supplied_context",
  } in
  {
    format_version = 1,
    id = declaration_id,
    source = seed.source,
    routes = std.array.map (fun route =>
      if route.target.kind == "record" then
        (std.record.remove "target" route) & {
          target = { kind = "record", definition = source_record },
        }
      else route
    ) seed.routes,
    rules = [
      text_rule "query_string" "statement" & {
        target_kind = "wildcard",
        meaning = "Preserve the source query code verbatim in the independently identified query observation. Do not parse SQL to infer an action or the identity of its targets. A present query_info requires query_string and at least one valid name or UID; every supplied identity must agree with the native owner. Context classification remains independently supplied.",
      },
      text_rule "data" "data_json" & {
        source_encoding = {kind = "json_value", max_bytes = 1048576},
        meaning = "Preserve query results as exact encoded JSON, including scalar roots, arrays, null, opaque dotted keys and exact number tokens. Refuse duplicate keys and output exceeding one MiB; never truncate or derive the reported byte count from this encoding. Original input remains retained.",
      },
      common "query_time" "executed_at" & {
        operation = "object_paired_timestamp_millis",
        source_datetime_field = "query_time_dt",
        meaning = "Normalize the reported query execution instant from epoch milliseconds or its datetime alias into one field. Supplied representations must describe the same instant; absence remains absence and invalid or conflicting values refuse the entire projection. The retained original input preserves exact datetime spelling and offset. This is not collection or ingestion time.",
      },
      common "bytes" "result_bytes" & {
        operation = "object_nonnegative_integer",
        forbidden_target_fields = [],
        meaning = "Preserve the reported nonnegative signed-64-bit size in bytes of query results. Do not calculate it from SQL, encoded JSON, network traffic or retained raw input. Zero is a value; missing is absent; negative, fractional and overflowing values refuse atomically.",
      },
    ],
  }
