let ecspect_shared_0 = {"cardinality"="scalar","fields"={"entity"={"cardinality"="scalar","fields"={"id"={"cardinality"="array"}}}}} in
# Complete Discovery evidence bodies with independent source associations/type.
let c = import "../../composition.ncl" in
let subjects = import "query-subjects.ncl" in
let session_source = import "session-source.ncl" in
let startup = import "startup-child.ncl" in
let device = import "../system-source-device.ncl" in
let connection_view = import "../source-connections.ncl" in
let registry_source = import "../../registry-source.ncl" in
let scalar = {cardinality = "scalar"} in
let qroot = "ecspect.target.query.source_evidence" in
let remove_keys = fun keys value => std.array.fold_left
  (fun acc key => if std.record.has_field key acc then std.record.remove key acc else acc) value keys in
let children = {
  connection_info = "network_connection", file = "file", folder = "folder",
  group = "admin_group", job = "job", kernel = "kernel", module = "module",
  network_interfaces = "network_interfaces", peripheral_device = "peripheral_device",
  process = "process", reg_key = "registry_key", reg_value = "registry_value",
  service = "service", session = "session", startup_item = "startup_item", user = "user",
} in
let selections = {
  connection_info = ["connection_info_ref"], file = ["file_ref"], folder = ["folder_ref"],
  group = ["group_ref"], job = ["job_ref", "job_metadata_ref"], kernel = ["kernel_ref"],
  module = ["module_ref"], network_interfaces = ["network_interface_refs"],
  peripheral_device = ["peripheral_device_ref"], process = ["process_ref"],
  reg_key = ["reg_key_ref"], reg_value = ["reg_value_ref"], service = [],
  session = ["session_ref", "session_metadata_ref", "session_empty"],
  startup_item = ["startup_item_ref"], user = ["user_ref"],
} in
let edge_routes = {
  connection_info = {leaf = "connection_info_ref", target = {root = "ecspect.target.connection_observation"}},
  file = {leaf = "file_ref", target = {root = "file", variant = "source_file"}},
  folder = {leaf = "folder_ref", target = {root = "file", variant = "source_file"}},
  group = {leaf = "group_ref", target = {root = "group", variant = {cases = ["subject_group"], untagged = true}}},
  job = {leaf = "job_ref", target = {root = "entity"}},
  job_metadata = {leaf = "job_metadata_ref", target = {root = "ecspect.target.job"}},
  kernel = {leaf = "kernel_ref", target = {root = "entity"}},
  module = {leaf = "module_ref", target = {root = "ecspect.target.module"}},
  peripheral_device = {leaf = "peripheral_device_ref", target = {root = "entity"}},
  process = {leaf = "process_ref", target = {root = "event.ecspect.process_source_observation", variant = "process"}},
  reg_key = {leaf = "reg_key_ref", target = {root = "ecspect.target.registry_key_observation"}},
  reg_value = {leaf = "reg_value_ref", target = {root = "ecspect.target.registry_value_observation"}},
  session = {leaf = "session_ref", target = {root = "entity"}},
  session_metadata = {leaf = "session_metadata_ref", target = {root = "ecspect.target", descend = [{field = "session"}]}},
  startup_item = {leaf = "startup_item_ref", target = {root = "entity"}},
  user = {leaf = "user_ref", target = {root = "user"}},
} in
let edge_names = std.array.flatten (std.record.values selections) in
# These exact legacy bans encoded competing source slots, now selected by Q.
# Other bans, conditional native meanings and every descendant annotation stay.
let former_slot_bans = [
  "ecspect.target.service.source_layout", "ecspect.target.query.service_ref",
  "ecspect.target.kernel", "ecspect.target.file", "ecspect.target.group", "ecspect.target.job",
  "ecspect.target.module", "ecspect.target.network", "ecspect.target.session",
  "ecspect.target.startup", "ecspect.target.registry",
] in
let relationship = {cardinality = "scalar", fields = {
  entity = scalar & {fields = {id = scalar}},
}} in
let qualified_connection_target = {
            "fields" = {
              "id" = {
                "cardinality" = "scalar",
                "required" = true,
              },
              "type" = {
                "cardinality" = "array",
                "min_items" = 1,
                "allowed_values" = ["session"],
              },
              "relationships.owns" = ecspect_shared_0,
              "relationships.administers" = ecspect_shared_0,
              "relationships.depends_on" = ecspect_shared_0,
            },
            "forbidden" = ["ecspect.job.identity_context", "ecspect.job.desired_uid", "ecspect.job.desired_name", "ecspect.job.desired_mechanism", "ecspect.job.desired_mechanism_label", "ecspect.job.unmapped_desired_mechanism_code", "ecspect.assessment.category", "ecspect.assessment.description", "ecspect.assessment.meets_criteria", "ecspect.check.description", "ecspect.check.severity", "ecspect.check.severity_label", "ecspect.check.standards", "ecspect.check.status", "ecspect.check.status_label", "ecspect.check.unmapped.severity_code", "ecspect.check.unmapped.status_code", "ecspect.check.version", "ecspect.classification", "ecspect.policy", "ecspect.policy.description", "ecspect.policy.is_applied", "ecspect.policy.version", "ecspect.resource", "ecspect.job", "ecspect.ai_model", "ecspect.classification_sources", "ecspect.network_interface", "ecspect.user_sources", "ecspect.application", "ecspect.script", "ecspect.kb_article.platform_selector", "ecspect.resource.resource_relationship", "ecspect.network_interface.hostname", "ecspect.network_interface.hostname_ref", "ecspect.network_interface.ip", "ecspect.network_interface.ip_ref", "ecspect.job.current_uid_ref", "ecspect.job.current_name_ref", "ecspect.job.current_mechanism_ref", "ecspect.job.current_mechanism_label_ref", "ecspect.kb_article.product_ref"],
          } in
let relationship_ref_names = [
  "api_token_primary_administers", "api_token_primary_depends_on", "api_token_primary_owns",
  "observable_resource_relationship_uid_value",
  "security_scan_primary_administers_uid_ref", "security_scan_primary_depends_on_uid_ref", "security_scan_primary_owns_uid_ref",
] in
let relationship_id_roots = {
  "entity.relationships.administers.entity.id" = "entity.relationships.administers",
  "entity.relationships.depends_on.entity.id" = "entity.relationships.depends_on",
  "entity.relationships.owns.entity.id" = "entity.relationships.owns",
} in
let relationship_id_target = fun route =>
  if std.record.has_field route.root relationship_id_roots then
    (std.record.remove "root" route) & {root = relationship_id_roots."%{route.root}", descend = [{field = "entity"}, {field = "id"}]}
  else route in
let relationship_reference = fun prior =>
  let route = prior.target in
  let mapped = relationship_id_target route in
  (std.record.remove "target" prior) & {target =
    if std.record.has_field "alternatives" route then
      (std.record.remove "alternatives" mapped) & {alternatives = std.array.map relationship_id_target route.alternatives}
    else mapped
  } in
let registry_key_cfg = {root = "ecspect.target.registry_key_observation", path = [], prefix = "discovery_registry_key", depth = 0} in
let registry_value_cfg = {root = "ecspect.target.registry_value_observation", path = [], prefix = "discovery_registry_value", depth = 0} in
{
  select = fun class_key body =>
    if class_key != "evidence_info" then false | std.contract.from_predicate (fun _ => false) else
    let old = body.variant.cases in
    # The complete user view retains all native bodies and source value layouts.
    # Its source identity minimum applies with every child, not just a group.
    let source_users = body.fields."user.target" & {
      any_of = old.admin_group.fields."user.target".any_of,
    } in
    # Reuse the original complete session metadata and explicit native owners;
    # only the new caller changes dotted relationship/session declarations.
    let seeded = (std.record.remove "fields" body) & {
      fields = remove_keys ["entity.relationships.owns.entity.id", "entity.relationships.administers.entity.id", "entity.relationships.depends_on.entity.id"] body.fields & {
        "ecspect.target.session" = old.session.fields."ecspect.target.session",
        "entity.relationships.owns" = relationship,
        "entity.relationships.administers" = relationship,
        "entity.relationships.depends_on" = relationship,
      },
    } in
    let with_session = session_source.select seeded in
    let nested_startup = startup.select ((std.record.remove "fields" old.startup_item) & {fields = (std.record.remove "file" old.startup_item.fields) & {file = with_session.fields.file}, record_references = {}}) in
    let selection_cases = std.record.map (fun child_key allowed => {
      fields = std.array.fold_left (fun acc leaf => acc & {"%{leaf}" = {}}) {} allowed,
      forbidden = std.array.filter (fun name => !(std.array.elem name allowed)) edge_names,
    } & (if allowed == [] then {} else {
      one_of = std.array.map (fun name => [name]) allowed,
    })) selections in
    let source_edges = std.record.map (fun name cfg => {
      "discovery_evidence_%{name}" = {
        source = {root = qroot,
          descend = [{field = cfg.leaf}]}, target = cfg.target,
      },
    }) edge_routes in
    # Local file refinements inherit the complete common kind declaration.
    let file_owner = fun prior =>
      let rule = prior.fields.file in
      (std.record.remove "fields" prior) & {fields = (std.record.remove "file" prior.fields) & {
        file = (std.record.remove "fields" rule) & {fields = rule.fields & {
          "ecspect.kind" = with_session.fields.file.fields."ecspect.kind",
        }},
      }} in
    let registry_observable = fun name leaf =>
      let prior = with_session.record_references."%{name}" in
      (std.record.remove "target" prior) & {target = (std.record.remove "root" prior.target) & {
        root = "registry", descend = [{field = leaf}],
      }} in
    let native_cases = std.record.map (fun child_key old_key =>
      let prior = old."%{old_key}" in
      let retained = (std.record.remove "forbidden" prior) & {
        forbidden = std.array.filter (fun path => !(std.array.elem path former_slot_bans)) prior.forbidden
          @ ["ecspect.target.query.evidence_type", "ecspect.target.context.entity_subject_presence"]
          @ (if child_key == "service" then [] else ["ecspect.target.service.source_layout", "ecspect.target.query.service_ref"]),
      } in
      if child_key == "file" || child_key == "folder" then subjects.select "file_query" (file_owner retained)
      else if child_key == "user" then retained
      else if child_key == "session" then
        (std.record.remove "fields" retained) & {fields = remove_keys ["ecspect.target.session", "entity.type"] retained.fields}
      else if child_key == "startup_item" then std.record.remove "record_references" (startup.select ((file_owner retained) & {record_references = {}}))
      else if child_key == "network_interfaces" then
        (std.record.remove "fields" retained) & {fields = (std.record.remove "entity.target" retained.fields) & {
          "entity.target" = remove_keys ["required", "presence"] retained.fields."entity.target",
        }}
      else if child_key == "connection_info" then
        let targets = retained.fields."entity.target" in
        let role = targets.fields."ecspect.context.role" in
        (std.record.remove "fields" retained) & {fields = (remove_keys ["network.direction", "network.transport", "network.iana_number", "network.community_id", "entity.target"] retained.fields) & {
          "entity.target" = (std.record.remove "fields" targets) & {fields = (std.record.remove "ecspect.context.role" targets.fields) & {
            "ecspect.context.role" = (std.record.remove "allowed_values" role) & {allowed_values = role.allowed_values @ ["connection"]},
          }},
        }}
      else if child_key == "reg_key" || child_key == "reg_value" then
        (std.record.remove "fields" (std.record.remove "forbidden" retained)) & {
          fields = remove_keys ["registry"] retained.fields,
          forbidden = std.array.filter (fun path => !(std.array.elem path ["registry.value", "registry.data"])) retained.forbidden,
        }
      else if child_key == "module" then
        (std.record.remove "fields" retained) & {fields = (std.record.remove "ecspect.target.module" retained.fields) & {
          "ecspect.target.module" = retained.fields."ecspect.target.module" & {fields = {unmapped_load_type_code = with_session.fields."ecspect.target.module".fields.unmapped_load_type_code, load_type_label = with_session.fields."ecspect.target.module".fields.load_type_label}, dependent_values = [{field = "unmapped_load_type_code", equals = 99, any_of = [["load_type_label"]]}]},
        }}
      else if child_key == "service" then
        (std.record.remove "fields" retained) & {fields = (remove_keys ["ecspect.target.service.source_layout"] retained.fields) & {
          "ecspect.target.service.source_layout" = scalar & {required = true, allowed_values = ["reported"]},
          "ecspect.target.query.service_ref" = scalar & {required = true},
        }}
      else retained
    ) children in
    let target_owner = with_session.fields."entity.target" in
    let target_roles = target_owner.variant in
    let session_fields = target_roles.cases.session.fields in
    let scalar_session = {fields = {id = session_fields.id}} in
    let other_child_roles = fun owner =>
      let allowed =
        if std.record.has_field "fields" owner
          && std.record.has_field target_roles.field owner.fields
          && std.record.has_field "allowed_values" owner.fields."%{target_roles.field}"
        then owner.fields."%{target_roles.field}".allowed_values else [] in
      let admitted_roles = std.record.filter (fun role _ =>
        allowed == [] || std.array.elem role allowed
      ) target_roles.cases in {
      field = target_roles.field,
      required = false,
      untagged = {},
      cases = std.record.map (fun role _ =>
        if role == "session" then scalar_session else {}
      ) admitted_roles,
    } in
    let mapped_cases = std.record.map (fun child selected =>
      let fields = selected.fields & {"%{qroot}" = selection_cases."%{child}"} in
      let guarded_fields =
        if child == "connection_info" then fields else
        let before = if std.record.has_field "entity.target" fields
          then fields."entity.target" else {cardinality = "scalar_or_array"} in
        let before_fields = if std.record.has_field "fields" before then before.fields else {} in
        let owner = if std.record.has_field target_roles.field before_fields then before else
          (remove_keys ["fields"] before) & {
            fields = before_fields & {"%{target_roles.field}" = target_owner.fields."%{target_roles.field}"},
          } in
        let role_rules = if std.record.has_field "variant" owner
          then owner.variant & {cases = {session = scalar_session}}
          else other_child_roles owner in
        (remove_keys ["entity.target"] fields) & {
          "entity.target" = (remove_keys ["variant"] owner) & {variant = role_rules},
        } in
      (std.record.remove "fields" selected) & {fields = guarded_fields}
    ) native_cases in
    # Conditional association presence refines the actual session holder locally.
    # The complete common session owner retains all primitive/credential checks.
    let session_condition = fun populated groups blocked => {fields = {
      "ecspect.target" = scalar & {required = true, fields = {
        session = scalar & (if populated then {required = true} else {}) & {
          fields = std.array.fold_left (fun acc leaf => acc & {"%{leaf}" = {}}) {}
            (session_source.identity_channels @ session_source.metadata_channels),
          forbidden = blocked,
        } & (if groups == [] then {} else {any_of = groups}),
      }},
    }} in
    let selected = (remove_keys ["fields", "variant", "if_present", "record_references", "record_json_text", "dependent_values", "not_together", "dependent_any_of"] with_session) & {
      fields = (remove_keys ["user.target", "ecspect.target.query.evidence_type", "ecspect.target.host_observation", "ecspect.target.event.host_observation_ref", "network.vlan.id", "entity.target", "registry.path", "registry.value", "ecspect.target.job"] with_session.fields) & {
        "user.target" = source_users,
        "ecspect.target.query.evidence_type" = scalar,
        "%{qroot}.child" = scalar & {required = true, allowed_values = std.record.fields children},
        "%{qroot}" = scalar & {required = true, fields = c.fields {
          classification = {
            reported_type_id = scalar & {required = true, allowed_values = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 99]},
            reported_type_label = scalar,
          },
          scalar_edges = c.fields (std.record.map (fun _ cfg => {"%{cfg.leaf}" = scalar}) edge_routes),
          lists = {network_interface_refs = {cardinality = "array", min_items = 0}, session_empty = scalar & {allowed_values = [true]}},
        },
          dependent_values = [{field = "reported_type_id", equals = 99, any_of = [["reported_type_label"]]}]},
        "ecspect.target.event.host_observation_ref" = device.fields."ecspect.target.event.host_observation_ref",
        "ecspect.target.host_observation" = (remove_keys ["required"] with_session.fields."ecspect.target.host_observation") & device.fields."ecspect.target.host_observation",
        network = {cardinality = "scalar_or_array", fields = {direction = {}, transport = {}, protocol = {}, iana_number = {}, community_id = {}, type = {}, "vlan.id" = with_session.fields."network.vlan.id"}},
        registry = {cardinality = "scalar_or_array", fields = {hive = {}, key = {}, path = with_session.fields."registry.path", value = with_session.fields."registry.value", data = scalar & {fields = {bytes = {}, type = {}, strings = {cardinality = "array"}}}}},
        "ecspect.target.registry_key_observation" = registry_source.key_body {cardinality = "array"},
        "ecspect.target.registry_value_observation" = registry_source.value_body {cardinality = "array"},
        "ecspect.target.connection_observation" = connection_view.fields."ecspect.target.connection_observation",
        "ecspect.target.job" = with_session.fields."ecspect.target.job" & scalar & {fields = {unmapped_type_code = {}}},
        "ecspect.target.network.socket_state" = scalar,
        "ecspect.target.network.socket_state_unmapped_code" = scalar & {allowed_values = [0]},
        "ecspect.target.network.socket_state_label" = scalar,
        "entity.type" = {},
        "entity.target" = (std.record.remove "variant" with_session.fields."entity.target") & {
          variant = (std.record.remove "cases" with_session.fields."entity.target".variant) & {
            cases = (std.record.remove "session" target_roles.cases) & {
              connection = qualified_connection_target,
              session = (std.record.remove "fields" target_roles.cases.session) & {
                fields = (std.record.remove "id" session_fields) & {
                  id = (std.record.remove "cardinality" session_fields.id) & {cardinality = "native"},
                  "raw.uid_alt" = scalar & {raw_type = "keyword"},
                },
              },
            },
          },
        },
      },
      variant = {field = "%{qroot}.child", required = true, cases = mapped_cases},
      if_present = c.fields {
        retained = remove_keys ["ecspect.target.context.entity_subject_presence"] with_session.if_present,
        session_presence = {
          "%{qroot}.session_ref" = session_condition true [["uid_ref"], ["uuid_ref"], ["uid_alt_ref"], ["credential_binding", "credential_occurrence_ref", "credential_uid_ref"]] [],
          "%{qroot}.session_metadata_ref" = session_condition true (std.array.map (fun name => [name]) session_source.metadata_channels) session_source.identity_channels,
          "%{qroot}.session_empty" = session_condition false [] (session_source.identity_channels @ session_source.metadata_channels),
        },
        metadata_job = {"%{qroot}.job_metadata_ref" = {fields = {
          "ecspect.target.job" = scalar & {required = true, fields = {unmapped_type_code = scalar & {required = true, allowed_values = [0]}}},
        }}},
      },
      record_references = c.fields {
        retained = remove_keys (["direct_service_source_parent", "host_context_vlan", "observable_registry_key_path_value", "observable_registry_value_name_as_resource_uid_value", "observable_registry_value_name_value"] @ relationship_ref_names) with_session.record_references,
        primary_relationships = std.array.fold_left (fun acc name => acc & {"%{name}" = relationship_reference with_session.record_references."%{name}"}) {} relationship_ref_names,
        scalar_edges = c.fields source_edges,
        source_lists = {discovery_evidence_network_interfaces = {
          source = {root = qroot, descend = [{field = "network_interface_refs"}]},
          target = {root = "entity.target", variant = "network_interface"},
        }},
        service = {direct_service_source_parent = {source = "ecspect.target.query.service_ref", target = {root = "ecspect.target.tracing_service", variant = "primary"}}},
        startup = nested_startup.record_references,
        vlan = {host_context_vlan = {source = {root = "ecspect.target.host_observation", descend = [{field = "vlan_ref"}]}, target = {root = "network", descend = [{field = "vlan.id"}], value_type = "string"}}},
        registry_observables = {
          observable_registry_key_path_value = registry_observable "observable_registry_key_path_value" "path",
          observable_registry_value_name_as_resource_uid_value = registry_observable "observable_registry_value_name_as_resource_uid_value" "value",
          observable_registry_value_name_value = registry_observable "observable_registry_value_name_value" "value",
        },
        registry_keys = registry_source.path_references registry_key_cfg,
        registry_values = registry_source.path_references registry_value_cfg,
        registry_slots = registry_source.value_references registry_value_cfg,
        connections = connection_view.record_references,
      },
      record_json_text = c.fields {retained = with_session.record_json_text, registry = registry_source.json_text registry_value_cfg},
      dependent_values = with_session.dependent_values,
      dependent_any_of = with_session.dependent_any_of,
      not_together = with_session.not_together @ [["ecspect.target.network.socket_state", "ecspect.target.network.socket_state_unmapped_code"]],
    } in
    startup.complete_process (startup.query_result selected) [
      {source = {root = qroot, descend = [{field = "process_ref"}]}},
      startup.process_root,
    ],
}
