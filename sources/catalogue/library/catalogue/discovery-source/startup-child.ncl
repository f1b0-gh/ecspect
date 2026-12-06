# Exact source-child associations shared by standalone and containing startup.
let c = import "../../composition.ncl" in
let process_view = import "../../process-source-complete.ncl" in
let subjects = import "query-subjects.ncl" in
let scalar = {cardinality = "scalar"} in
let edge_root = "ecspect.target.startup.source_child" in
let remove_keys = fun keys value => std.array.fold_left
  (fun acc key => if std.record.has_field key acc then std.record.remove key acc else acc) value keys in
# Local complete native views preserve each caller's existing owner geometry.
let native_user = fun prior =>
  let old = prior.fields in
  let donor = process_view.native_user_view in
  let donor_group = donor.fields.group in
  let native_group_body = if std.record.has_field "group" old then donor_group & old.group
    else (std.record.remove "cardinality" donor_group) & {
      cardinality = "scalar_or_array",
      fields = donor_group.fields & {id = old."group.id", name = old."group.name"},
    } in
  (std.record.remove "cardinality" (std.record.remove "fields" donor)) &
  (std.record.remove "fields" prior) & {
    fields = (std.record.remove "group" donor.fields) &
      (remove_keys ["group", "group.id", "group.name"] old) & {group = native_group_body},
  } in
let effective_leaves = ["email", "entity.attributes.permissions", "full_name", "group.id", "group.name", "id", "name", "roles"] in
let effective_keys = std.array.map (fun leaf => "user.effective.%{leaf}") effective_leaves in
let native_fields = fun common_fields =>
  if std.record.has_field "user" common_fields then
    let primary_user = common_fields.user in
    let manager_case = primary_user.variant.cases.directory_manager in
    let supervision = manager_case.fields."entity.relationships.supervises.user" in
    (std.record.remove "user" common_fields) & {user =
      (remove_keys ["fields", "variant", "dependent_values"] primary_user) & {
        fields = (remove_keys ["target", "effective"] primary_user.fields) & {
          "entity.relationships.supervises.user" = std.record.remove "required" supervision,
          target = native_user primary_user.fields.target,
          effective = native_user primary_user.fields.effective,
        },
        variant = (std.record.remove "cases" primary_user.variant) & {cases =
          (std.record.remove "directory_manager" primary_user.variant.cases) & {
            directory_manager = (std.record.remove "fields" manager_case) & {fields =
              std.record.remove "entity.relationships.supervises.user" manager_case.fields},
          }},
        dependent_values = (if std.record.has_field "dependent_values" primary_user then primary_user.dependent_values else []) @ [
          {field = "ecspect.inventory.context", equals = "directory_manager", any_of = [["entity.relationships.supervises.user"]]},
        ],
      }}
  else (remove_keys (["user.target"] @ effective_keys) common_fields) & {
    "user.entity.relationships.supervises.user" = process_view.native_user_view.fields."entity.relationships.supervises.user",
    "user.ecspect.identity.risk_layout" = process_view.native_user_view.fields."ecspect.identity.risk_layout",
    "user.ecspect.identity.type_layout" = process_view.native_user_view.fields."ecspect.identity.type_layout",
    "user.target" = native_user common_fields."user.target",
    "user.effective" = native_user {cardinality = "scalar", fields =
      std.record.from_array (std.array.map (fun leaf => {field = leaf, value = common_fields."user.effective.%{leaf}"}) effective_leaves)},
  } in
let native_routes = fun fields => {"host.geo" = {"root" = "host", "descend" = [{"field" = "geo"}]}, "host.target" = {"root" = "host", "descend" = [{"field" = "target"}]}} & (if std.record.has_field "user" fields then {"user.domain" = {"root" = "user", "descend" = [{"field" = "domain"}]}, "user.email" = {"root" = "user", "descend" = [{"field" = "email"}]}, "user.entity.attributes.permissions" = {"root" = "user", "descend" = [{"field" = "entity.attributes.permissions"}]}, "user.entity.display_name" = {"root" = "user", "descend" = [{"field" = "entity.display_name"}]}, "user.entity.sub_type" = {"root" = "user", "descend" = [{"field" = "entity.sub_type"}]}, "user.full_name" = {"root" = "user", "descend" = [{"field" = "full_name"}]}, "user.group" = {"root" = "user", "descend" = [{"field" = "group"}]}, "user.id" = {"root" = "user", "descend" = [{"field" = "id"}]}, "user.name" = {"root" = "user", "descend" = [{"field" = "name"}]}, "user.risk.calculated_score" = {"root" = "user", "descend" = [{"field" = "risk.calculated_score"}]}, "user.risk.calculated_score_norm" = {"root" = "user", "descend" = [{"field" = "risk.calculated_score_norm"}]}, "user.risk.static_level" = {"root" = "user", "descend" = [{"field" = "risk.static_level"}]}, "user.risk.static_score" = {"root" = "user", "descend" = [{"field" = "risk.static_score"}]}, "user.risk.static_score_norm" = {"root" = "user", "descend" = [{"field" = "risk.static_score_norm"}]}, "user.roles" = {"root" = "user", "descend" = [{"field" = "roles"}]}, "user.entity.relationships.supervises.user" = {"root" = "user", "variant" = "directory_manager", "descend" = [{"field" = "entity.relationships.supervises.user"}]}, "user.target" = {"root" = "user", "descend" = [{"field" = "target"}]}, "user.effective" = {"root" = "user", "descend" = [{"field" = "effective"}]}} else {"user.effective.email" = {"root" = "user.effective", "descend" = [{"field" = "email"}]}, "user.effective.entity.attributes.permissions" = {"root" = "user.effective", "descend" = [{"field" = "entity.attributes.permissions"}]}, "user.effective.full_name" = {"root" = "user.effective", "descend" = [{"field" = "full_name"}]}, "user.effective.group.id" = {"root" = "user.effective", "descend" = [{"field" = "group"}, {"field" = "id"}]}, "user.effective.group.name" = {"root" = "user.effective", "descend" = [{"field" = "group"}, {"field" = "name"}]}, "user.effective.id" = {"root" = "user.effective", "descend" = [{"field" = "id"}]}, "user.effective.name" = {"root" = "user.effective", "descend" = [{"field" = "name"}]}, "user.effective.roles" = {"root" = "user.effective", "descend" = [{"field" = "roles"}]}, "user.effective.group" = {"root" = "user.effective", "descend" = [{"field" = "group"}]}}) in
let native_route = {apply = fun routes route =>
  let object = if std.is_string route then {root = route} else route in
  let rebound = if std.record.has_field object.root routes then
    (remove_keys ["root", "descend", "alternatives"] object) & {
      root = routes."%{object.root}".root,
      descend = routes."%{object.root}".descend @ (if std.record.has_field "descend" object then object.descend else []),
    } & (if std.record.has_field "variant" routes."%{object.root}" then {variant = routes."%{object.root}".variant} else {}) else (if std.record.has_field "alternatives" object then std.record.remove "alternatives" object else object) in
  rebound & (if std.record.has_field "alternatives" object then
    {alternatives = std.array.map (apply routes) object.alternatives} else {})} in
let structured_group_observables = ["observable_group_name_user_effective_group_as_resource_uid_value", "observable_group_name_user_effective_group_value", "observable_group_name_user_target_group_as_resource_uid_value", "observable_group_name_user_target_group_value", "observable_group_uid_user_effective_group_value", "observable_group_uid_user_target_group_value"] in
let structured_group_observable = fun route =>
  (std.record.remove "descend" route) & {descend = std.array.fold_left
    (fun steps step => if step.field == "group.name" || step.field == "group.id"
      then steps @ [{field = "group"}, (std.record.remove "field" step) & {
        field = if step.field == "group.name" then "name" else "id",
      }] else steps @ [step]) [] route.descend} in
let native_references = fun fields references =>
  std.record.map (fun name reference =>
    let prior_target = if std.record.has_field "user" fields && std.array.elem name structured_group_observables
      then structured_group_observable reference.target else reference.target in
    (remove_keys ["target", "mirror"] reference) & {
      target = native_route.apply (native_routes fields) prior_target,
    } & (if std.record.has_field "mirror" reference then {mirror =
      (remove_keys ["source", "target"] reference.mirror) & {
        source = native_route.apply (native_routes fields) reference.mirror.source,
        target = native_route.apply (native_routes fields) reference.mirror.target,
      }} else {})) references in
let source_user_root = "event.ecspect.user_source_observation" in
let complete_source_user = fun prior =>
  let donor = process_view.source_user_owner.fields."%{source_user_root}" in
  (remove_keys ["fields", "variant"] prior) & {
    not_together = donor.not_together,
    fields = (std.record.remove "user" prior.fields) & {
      user =
        let local_user = prior.fields.user in
        let donor_user = donor.fields.user in
        (remove_keys ["fields", "variant", "dependent_values"] local_user) & {
          fields = (std.record.remove "binding" local_user.fields) & {
            directory_supervision_ref = donor_user.fields.directory_supervision_ref,
            binding = (std.record.remove "allowed_values" local_user.fields.binding) & {
              allowed_values = local_user.fields.binding.allowed_values @ ["manager_user"],
            },
          },
          variant = (std.record.remove "cases" local_user.variant) & {cases =
            (std.record.map (fun binding selected =>
              (std.record.remove "forbidden" selected) & {forbidden = selected.forbidden @ ["directory_supervision_ref"]}
            ) local_user.variant.cases) & {manager_user = donor_user.variant.cases.manager_user}},
          dependent_values = local_user.dependent_values @ [
            {field = "binding", equals = "manager_user", any_of = [["user_ref"]]},
          ],
        },
      directory_manager_ref = donor.fields.directory_manager_ref,
    },
    variant = (std.record.remove "cases" prior.variant) & {cases =
      (std.record.map (fun context selected =>
        (if std.record.has_field "forbidden" selected then std.record.remove "forbidden" selected else selected) & {
          forbidden = (if std.record.has_field "forbidden" selected then selected.forbidden else []) @ ["user.directory_supervision_ref"],
        }) prior.variant.cases) & {directory_manager = donor.variant.cases.directory_manager}},
  } in
let source_user_tree = fun tree =>
  (remove_keys ["nodes", "children", "roots"] tree) & {
    nodes = (std.record.remove "variant" tree.nodes) & {variant =
      (std.record.remove "cases" tree.nodes.variant) & {cases = tree.nodes.variant.cases @ ["directory_manager"]}},
    children = tree.children & {directory_manager_ref = {variant = "directory_manager"}},
    roots = tree.roots @ process_view.source_user_process_roots,
  } in
let edge_cases = {
  driver = {fields = {driver_file_ref = scalar & {required = true}}, forbidden = ["process_ref", "win_service_ref"]},
  job = {forbidden = ["driver_file_ref", "process_ref", "win_service_ref"]},
  process = {fields = {process_ref = scalar & {required = true}}, forbidden = ["driver_file_ref", "win_service_ref"]},
  win_service = {fields = {win_service_ref = scalar & {required = true}}, forbidden = ["driver_file_ref", "process_ref"]},
} in
let edge_reference = fun leaf target_route => {
  source = {root = edge_root, descend = [{field = leaf}]},
  target = target_route,
} in
{
  # Upgrade only new source callers to the complete process observation owner.
  # Keep every old tree root and add only the actually selected source edges.
  complete_process = fun body extra_roots =>
    let old_tree = body.record_trees.activity_process_relationships in
    (remove_keys ["fields", "record_references", "record_trees", "record_json_text", "record_environment_bindings", "if_present"] body) & {
      fields = c.fields {
        retained = native_fields (remove_keys ((std.record.fields process_view.fields) @ [source_user_root]) body.fields),
        source_user = {"%{source_user_root}" = complete_source_user body.fields."%{source_user_root}"},
        complete = process_view.fields,
      },
      record_references = native_references body.fields (c.fields {
        retained = remove_keys (std.record.fields process_view.record_references) body.record_references,
        complete = process_view.record_references,
        source_manager = {
          source_user_directory_manager = process_view.source_user_owner.record_references.source_user_directory_manager,
          source_user_directory_supervision = process_view.source_user_owner.record_references.source_user_directory_supervision,
        },
      }),
      record_trees = (remove_keys ["activity_process_relationships", "source_user_occurrences"] body.record_trees) & {
        source_user_occurrences = source_user_tree body.record_trees.source_user_occurrences,
        activity_process_relationships = (std.record.remove "roots" old_tree) & {roots = old_tree.roots @ extra_roots},
      },
      if_present = body.if_present & process_view.source_user_owner.if_present,
      record_json_text = c.fields {
        retained = remove_keys (std.record.fields process_view.record_json_text) body.record_json_text,
        complete = process_view.record_json_text,
      },
      record_environment_bindings = c.fields {
        retained = remove_keys (std.record.fields process_view.record_environment_bindings) body.record_environment_bindings,
        complete = process_view.record_environment_bindings,
      },
    },
  query_result = fun body =>
    (remove_keys ["fields", "one_of", "dependent_values"] body) & {
      fields = (remove_keys (std.record.fields subjects.query_result.fields) body.fields) & subjects.query_result.fields,
      one_of = subjects.query_result.one_of,
      dependent_values = std.array.filter (fun rule => rule.field != "ecspect.target.query.unmapped_result_code") body.dependent_values @ subjects.query_result.dependent_values,
    },
  process_root = {source = {root = edge_root, descend = [{field = "process_ref"}]}},
  select = fun initial =>
    let body = subjects.select "file_query" initial in
    let legacy = body.variant in
    let untagged = std.record.remove "one_of" legacy.untagged in
    let ordinary_child = (std.record.remove "forbidden" untagged) & {
      forbidden = untagged.forbidden @ ["ecspect.target.startup.resource_kind"],
    } in
    (remove_keys ["variant", "fields", "record_references"] body) & {
      fields = body.fields & {
        "%{edge_root}.kind" = scalar & {required = true, allowed_values = ["driver", "job", "process", "win_service"]},
        "%{edge_root}" = scalar & {required = true, fields = {
          subject_ref = scalar & {required = true},
          driver_file_ref = scalar, process_ref = scalar, win_service_ref = scalar,
        }},
      },
      variant = {field = "%{edge_root}.kind", required = true, cases = std.record.map (fun kind selected =>
        (std.record.remove "fields" selected) & {fields = selected.fields & {
          "%{edge_root}" = edge_cases."%{kind}",
        }}) {
        driver = ordinary_child,
        process = ordinary_child,
        win_service = ordinary_child,
        job = (std.record.remove "fields" legacy.cases.job) & {
          fields = legacy.cases.job.fields & {
            "ecspect.target.startup.resource_kind" = scalar & {required = true, allowed_values = ["job"]},
          },
        },
      }},
      record_references = c.fields {
        retained = body.record_references,
        source_child = {
          discovery_startup_subject = {source = {root = edge_root, descend = [{field = "subject_ref"}]}, target = {root = "entity"}},
          discovery_startup_driver = edge_reference "driver_file_ref" {root = "file", variant = "source_file"},
          discovery_startup_process = edge_reference "process_ref" {root = "event.ecspect.process_source_observation", variant = "process"},
          discovery_startup_windows_service = (edge_reference "win_service_ref" {root = "ecspect.target.service_observation", variant = "primary"}) & {requires = ["name_ref"]},
        },
      },
    },
}
