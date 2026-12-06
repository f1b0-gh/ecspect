({
  ecspect_shared_0 = {"allowed_values"=["producer","alternate","producer_alternate","producer_numeric","producer_alternate_numeric","employee","producer_employee","alternate_employee","producer_alternate_employee","producer_numeric_employee","producer_alternate_numeric_employee","distinguished","producer_distinguished","alternate_distinguished","producer_alternate_distinguished","producer_numeric_distinguished","producer_alternate_numeric_distinguished","employee_distinguished","producer_employee_distinguished","alternate_employee_distinguished","producer_alternate_employee_distinguished","producer_numeric_employee_distinguished","producer_alternate_numeric_employee_distinguished"]},
  ecspect_shared_1 = {"allowed_values"=["account_numeric","producer_account_numeric","alternate_account_numeric","producer_alternate_account_numeric","producer_numeric_account_numeric","producer_alternate_numeric_account_numeric","employee_account_numeric","producer_employee_account_numeric","alternate_employee_account_numeric","producer_alternate_employee_account_numeric","producer_numeric_employee_account_numeric","producer_alternate_numeric_employee_account_numeric","distinguished_account_numeric","producer_distinguished_account_numeric","alternate_distinguished_account_numeric","producer_alternate_distinguished_account_numeric","producer_numeric_distinguished_account_numeric","producer_alternate_numeric_distinguished_account_numeric","employee_distinguished_account_numeric","producer_employee_distinguished_account_numeric","alternate_employee_distinguished_account_numeric","producer_alternate_employee_distinguished_account_numeric","producer_numeric_employee_distinguished_account_numeric","producer_alternate_numeric_employee_distinguished_account_numeric"],"required"=true},
  ecspect_shared_2 = {"root"="user.id","value_type"="string","alternatives"=[{"root"="user.target","value_type"="string","descend"=[{"field"="id"}]},{"root"="user.effective","value_type"="string","descend"=[{"field"="id"}]}]},
  ecspect_shared_3 = {"allowed_values"=["account","producer_account","alternate_account","producer_alternate_account","producer_numeric_account","producer_alternate_numeric_account","employee_account","producer_employee_account","alternate_employee_account","producer_alternate_employee_account","producer_numeric_employee_account","producer_alternate_numeric_employee_account","distinguished_account","producer_distinguished_account","alternate_distinguished_account","producer_alternate_distinguished_account","producer_numeric_distinguished_account","producer_alternate_numeric_distinguished_account","employee_distinguished_account","producer_employee_distinguished_account","alternate_employee_distinguished_account","producer_alternate_employee_distinguished_account","producer_numeric_employee_distinguished_account","producer_alternate_numeric_employee_distinguished_account"],"required"=true},
  ecspect_shared_4 = {"root"="source","descend"=[{"field"="user"},{"field"="id"}],"value_type"="string","alternatives"=[{"root"="destination","descend"=[{"field"="user"},{"field"="id"}],"value_type"="string"},{"root"="client.user","descend"=[{"field"="id"}],"value_type"="string"},{"root"="server.user","descend"=[{"field"="id"}],"value_type"="string"}]},
  ecspect_shared_5 = {"root"="user.email","value_type"="string","predicates"={"lexical"="ocsf_email"},"alternatives"=[{"root"="user.target","value_type"="string","predicates"={"lexical"="ocsf_email"},"descend"=[{"field"="email"}]},{"root"="user.effective","value_type"="string","predicates"={"lexical"="ocsf_email"},"descend"=[{"field"="email"}]}]},
  ecspect_shared_6 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="id"},
  ecspect_shared_7 = {"root"="source","descend"=[{"field"="user"},{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"},"alternatives"=[{"root"="destination","descend"=[{"field"="user"},{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="client.user","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="server.user","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}}]},
  ecspect_shared_8 = {"root"="user.entity.display_name","value_type"="string","alternatives"=[{"root"="user.target","value_type"="string","descend"=[{"field"="entity.display_name"}]},{"root"="user.effective","value_type"="string","descend"=[{"field"="entity.display_name"}]}]},
  ecspect_shared_9 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string","string"]}}},
  ecspect_shared_10 = {"required"=true,"cardinality"="array","keyword_tuple"=["string","string"]},
  ecspect_shared_11 = [{"field"="id"}],
  ecspect_shared_12 = {"required"=true,"cardinality"="array","keyword_tuple"=["string","string","string"]},
  ecspect_shared_13 = {"root"="user.risk.static_level","value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]},"alternatives"=[{"root"="user.target","value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]},"descend"=[{"field"="risk.static_level"}]},{"root"="user.effective","value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]},"descend"=[{"field"="risk.static_level"}]}]},
  ecspect_shared_14 = {"root"="user.entity.sub_type","value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]},"alternatives"=[{"root"="user.target","value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]},"descend"=[{"field"="entity.sub_type"}]},{"root"="user.effective","value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]},"descend"=[{"field"="entity.sub_type"}]}]},
  ecspect_shared_15 = {"root"="user.risk.calculated_score_norm","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"descend"=[{"field"="risk.calculated_score_norm"}]},{"root"="user.effective","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"descend"=[{"field"="risk.calculated_score_norm"}]}]},
  ecspect_shared_16 = {"field"="user","variant"="manager_user"},
  ecspect_shared_17 = {"root"="user.risk.static_score_norm","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"descend"=[{"field"="risk.static_score_norm"}]},{"root"="user.effective","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"descend"=[{"field"="risk.static_score_norm"}]}]},
  ecspect_shared_18 = {"root"="user.risk.calculated_score","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"descend"=[{"field"="risk.calculated_score"}]},{"root"="user.effective","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"descend"=[{"field"="risk.calculated_score"}]}]},
  ecspect_shared_19 = {"root"="user.risk.static_score","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"descend"=[{"field"="risk.static_score"}]},{"root"="user.effective","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"descend"=[{"field"="risk.static_score"}]}]},
  ecspect_shared_20 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string","string","long_decimal"]}}},
  ecspect_shared_21 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string","long_decimal"]}}},
  ecspect_shared_22 = {"required"=true,"cardinality"="array","keyword_tuple"=["string"]},
  ecspect_shared_23 = {"field"="user","variant"="changed_user"},
  ecspect_shared_24 = {"field"="user","variant"="native_user"},
  ecspect_shared_25 = {"cardinality"="scalar","required"=true},
  ecspect_shared_26 = {"cardinality"="scalar","lexical"="ocsf_datetime"},
  ecspect_shared_27 = [{"field"="user"},{"field"="id"}],
  ecspect_shared_28 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string","string","string"]}}},
  ecspect_shared_29 = {"cardinality"="scalar","fields"={"latitude"={"cardinality"="scalar","lexical"="json_number"},"longitude"={"cardinality"="scalar","lexical"="json_number"}},"one_of"=[["latitude"],["longitude"]]},
  ecspect_shared_30 = {"root"="related","descend"=[{"field"="user"}],"value_type"="string"},
  ecspect_shared_31 = {"root"="user.entity.attributes.permissions","value_type"="string","alternatives"=[{"root"="user.target","value_type"="string","descend"=[{"field"="entity.attributes.permissions"}]},{"root"="user.effective","value_type"="string","descend"=[{"field"="entity.attributes.permissions"}]}]},
  ecspect_shared_32 = ["ecspect.identity.name_layout","ecspect.account.organization_ref","ecspect.account.cloud_account_ref","ecspect.account.cloud_project_ref"],
  ecspect_shared_33 = {"root"="user.risk.static_level","value_type"="string","alternatives"=[{"root"="user.target","value_type"="string","descend"=[{"field"="risk.static_level"}]},{"root"="user.effective","value_type"="string","descend"=[{"field"="risk.static_level"}]}]},
  ecspect_shared_34 = {"root"="user.entity.sub_type","value_type"="string","alternatives"=[{"root"="user.target","value_type"="string","descend"=[{"field"="entity.sub_type"}]},{"root"="user.effective","value_type"="string","descend"=[{"field"="entity.sub_type"}]}]},
  ecspect_shared_35 = {"root"="user.full_name","value_type"="string","alternatives"=[{"root"="user.target","value_type"="string","descend"=[{"field"="full_name"}]},{"root"="user.effective","value_type"="string","descend"=[{"field"="full_name"}]}]},
  ecspect_shared_36 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string","string","string","long_decimal"]}}},
  ecspect_shared_37 = {"root"="user.domain","value_type"="string","alternatives"=[{"root"="user.target","value_type"="string","descend"=[{"field"="domain"}]},{"root"="user.effective","value_type"="string","descend"=[{"field"="domain"}]}]},
  ecspect_shared_38 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="email"},
  ecspect_shared_39 = {"root"="user.name","value_type"="string","alternatives"=[{"root"="user.target","value_type"="string","descend"=[{"field"="name"}]},{"root"="user.effective","value_type"="string","descend"=[{"field"="name"}]}]},
  ecspect_shared_40 = {"forbidden"=["user.directory_supervision_ref"]},
  ecspect_shared_41 = [{"field"="email"}],
  ecspect_shared_42 = {"field"="user","variant"="observed_identifiers"},
  ecspect_shared_43 = {"root"="user.group","alternatives"=[{"root"="user.target","descend"=[{"field"="group"}]},{"root"="user.effective","descend"=[{"field"="group"}]}]},
  ecspect_shared_44 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.display_name"},
  ecspect_shared_45 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_level"},
  ecspect_shared_46 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.sub_type"},
  ecspect_shared_47 = [{"field"="entity.display_name"}],
  ecspect_shared_48 = {"field"="user","variant"="endpoint_user"},
  ecspect_shared_49 = [{"field"="risk.static_level"}],
  ecspect_shared_50 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string","long_decimal","string","string"]}}},
  ecspect_shared_51 = [{"field"="entity.sub_type"}],
  ecspect_shared_52 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","long_decimal","string","string"]}}},
  ecspect_shared_53 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string","long_decimal","string"]}}},
  ecspect_shared_54 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","long_decimal"]}}},
  ecspect_shared_55 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","long_decimal","string"]}}},
  ecspect_shared_56 = {"allowed_values"=["info","low","medium","high","critical"]},
  ecspect_shared_57 = {"allowed_values"=["user","admin","system","service"]},
  ecspect_shared_58 = {"root"="user","alternatives"=[{"root"="user.target"},{"root"="user.effective"}]},
  ecspect_shared_59 = {"field"="ecspect.user_sources"},
  ecspect_shared_60 = [{"field"="user"}],
  ecspect_shared_61 = {"required"=true,"allowed_values"=["display_name","uid_display_name","uid_numeric_display_name"]},
  ecspect_shared_62 = [["name"],["ecspect.account.identity_layout"]],
  ecspect_shared_63 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="full_name"},
  ecspect_shared_64 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string","long_decimal","string","string","long_decimal"]}}},
  ecspect_shared_65 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="domain"},
  ecspect_shared_66 = [{"field"="full_name"}],
  ecspect_shared_67 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="group"},
  ecspect_shared_68 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="name"},
  ecspect_shared_69 = {"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","long_decimal","string","string","long_decimal"]}}},
  ecspect_shared_70 = {"fields"={"entity.display_name"={"cardinality"="array","required"=true,"keyword_tuple"=["string"]}}},
  ecspect_shared_71 = [{"field"="domain"}],
  ecspect_shared_72 = [{"field"="group"}],
  ecspect_shared_73 = ["ecspect.account.organization_ref","ecspect.account.cloud_account_ref","ecspect.account.cloud_project_ref"],
  ecspect_shared_74 = {"required"=true,"allowed_values"=["account","reported_account","directory_account","reported_directory_account"]},
  ecspect_shared_75 = [{"field"="name"}],
  ecspect_shared_76 = {"cardinality"="scalar"},
  ecspect_shared_77 = {"cases"=["infected_file","source_file","related_file"],"untagged"=true},
  ecspect_shared_78 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.attributes.permissions"},
  ecspect_shared_79 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.calculated_score_norm"},
  ecspect_shared_80 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_score_norm"},
  ecspect_shared_81 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.calculated_score"},
  ecspect_shared_82 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_score"},
  ecspect_shared_83 = {"root"="cloud","alternatives"=[{"root"="cloud.origin"},{"root"="cloud.target"}]},
  ecspect_shared_84 = {"required"=true,"cardinality"="scalar"},
  ecspect_shared_85 = {"root"="event.ecspect.user_relationships","descend"=[{"field"="assignee_ref"}]},
  ecspect_shared_86 = [{"field"="user"},{"field"="full_name"}],
  ecspect_shared_87 = {"cardinality"="array"},
  ecspect_shared_88 = [{"field"="user"},{"field"="domain"}],
  ecspect_shared_89 = [{"field"="user"},{"field"="group"}],
  ecspect_shared_90 = [{"field"="user"},{"field"="name"}],
  ecspect_shared_91 = {"fields"={"id"={"cardinality"="scalar"}}},
  ecspect_shared_92 = {"field"="directory_distinguished_name_ref"},
  ecspect_shared_93 = {"cardinality"="array","max_items"=0},
  ecspect_shared_94 = [{"field"="ecspect.user_sources.resource_owner_ref"}],
  ecspect_shared_95 = [{"field"="ecspect.user_sources.resource_user_ref"}],
  ecspect_shared_96 = [{"field"="entity.relationships.supervises.user"}],
  ecspect_shared_97 = {"field"="directory_employee_uid_ref"},
  ecspect_shared_98 = [{"field"="ecspect.account.identity_layout"}],
  ecspect_shared_99 = [{"field"="owner_user_ref"}],
  ecspect_shared_100 = {"kind"="target_reference","field"="parent_ref"},
  ecspect_shared_101 = [{"field"="owner_ref"}],
  ecspect_shared_102 = {"cardinality"="native","minimum"=0,"maximum"=100},
  ecspect_shared_103 = {"field"="directory_manager_ref"},
  ecspect_shared_104 = {"field"="related_manager_ref"},
  ecspect_shared_105 = [["value"],["values"]],
  ecspect_shared_106 = {"cardinality"="scalar","allowed_values"=[0,99]},
  ecspect_shared_107 = {"field"="risk_calculated_score_norm_ref"},
  ecspect_shared_108 = {"cardinality"="scalar","allowed_values"=[99]},
  ecspect_shared_109 = {"field"="directory_display_name_ref"},
  ecspect_shared_110 = {"field"="risk_static_score_norm_ref"},
  ecspect_shared_111 = {"field"="risk_calculated_score_ref"},
  ecspect_shared_112 = {"root"="entity.target","variant"="credential"},
  ecspect_shared_113 = {"field"="ecspect.indicator"},
  ecspect_shared_114 = ["account_identity_ref","directory_manager_relation_ref","directory_supervision_ref"],
  ecspect_compaction_result = (
# Explicit complete Finding view; unrelated callers keep the catalogue projection.
let c = import "composition.ncl" in
let old = import "catalogue/process-source-observations.ncl" in
let source_sessions = import "process-source/session.ncl" in
let source_users = import "process-source/user.ncl" in
let source_groups = import "process-source/group.ncl" in
let source_intrinsics = import "process-source/intrinsics.ncl" in
let source_environments = import "process-source/environment.ncl" in
let source_children = import "process-source/children.ncl" in
let process_root = "event.ecspect.process_source_observation" in
let prior = old.fields."%{process_root}" in
let native_prior = prior.fields.native in
let native_additions = {
  tid_ref = {cardinality = "scalar"}, ptid_ref = {cardinality = "scalar"},
  terminated_time_ref = {cardinality = "scalar"}, terminated_time_dt_ref = {cardinality = "scalar"},
} in
let full_only = ["session", "user", "group", "environment", "sandbox", "integrity_level", "integrity_label", "integrity_unmapped_code", "loaded_module_refs", "file_ref", "container_ref", "hosted_service_refs", "ai_agent_ref", "hosted_ai_agent_refs", "xattributes_json", "native.tid_ref", "native.ptid_ref", "native.terminated_time_ref", "native.terminated_time_dt_ref"] in
let native_body = (std.record.remove "fields" (std.record.remove "variant" native_prior)) & {
  fields = c.fields {prior = native_prior.fields, complete = native_additions},
  variant = (std.record.remove "cases" native_prior.variant) & {cases =
    std.record.map (fun binding body =>
      if binding == "primary" || binding == "parent" then body
      else (if std.record.has_field "forbidden" body then std.record.remove "forbidden" body else body) & {forbidden =
        (if std.record.has_field "forbidden" body then body.forbidden else []) @ std.record.fields native_additions}
    ) native_prior.variant.cases},
} in
let observation = (std.record.remove "fields" (std.record.remove "variant" prior)) & {
  fields = c.fields {
    retained = std.record.remove "native" prior.fields,
    native = {native = native_body},
    intrinsics = source_intrinsics.fields,
    children = source_children.fields,
    bodies = {session = source_sessions.body, user = source_users.source_body, group = source_groups.body, environment = source_environments.body},
  },
  variant = (std.record.remove "cases" prior.variant) & {cases =
    std.record.map (fun context body =>
      if context == "ancestry" || context == "lineage"
      then (if std.record.has_field "forbidden" body then std.record.remove "forbidden" body else body) & {forbidden = body.forbidden @ full_only}
      else body
    ) prior.variant.cases},
  not_together = source_intrinsics.not_together,
  dependent_values = source_intrinsics.dependent_values,
} in
let native_target = fun leaf kind => {
  root = "process", descend = [{field = leaf}], value_type = kind,
  alternatives = [{root = "process", descend = [{field = "parent"}, {field = leaf}], value_type = kind}],
} in
let native_reference = fun source_leaf leaf kind => {
  source = {root = process_root, descend = [{field = "native"}, {field = source_leaf}]},
  target = native_target leaf kind,
  within = {kind = "source_ancestor_reference", depth = 1, field = "native_ref", target_field = leaf},
} in
let thread_reference = fun source_leaf scalar_layout tuple_index => {
  source = {root = process_root, descend = [{field = "native"}, {field = source_leaf}]},
  target = native_target "thread.id" "number",
  within = {kind = "source_ancestor_selection", depth = 1, field = "native_ref", cases = [
    {selectors = {"ecspect.identity.thread_layout" = [scalar_layout]}, target_field = "thread.id"},
    {selectors = {"ecspect.identity.thread_layout" = ["legacy_current"]}, target_field = "thread.id", index = tuple_index},
  ]},
} in
let identity_selection = fun source_leaf case_table => {
  source = {root = process_root, descend = [{field = "native", variant = {cases = ["primary", "parent"]}}, {field = source_leaf}]},
  target = native_target "entity_id" "string",
  within = {kind = "source_ancestor_selection", depth = 1, field = "native_ref", cases = case_table},
} in
let identity_case = fun layouts tuple_index => {selectors = {"ecspect.identity.layout" = layouts}, target_field = "entity_id", index = tuple_index} in
let untagged_identity = {selectors = {"ecspect.identity.layout" = {absent = true}}, target_field = "entity_id", selection = "untagged_field"} in

{
  # Complete source-user owner retained once; callers select applicable manager dependencies.
  source_user_owner = (
let role_cases = import "owned-user-identity-selection.ncl" in
let actual_location_component = import "actual-directory-location.ncl" in
let finding_location = import "endpoint-source-location.ncl" in
let c = import "composition.ncl" in
# users / source observations: complete local source facts and their owned rules.
let body = {
  "fields" = {
    "event.ecspect.user_relationships" = {
      "cardinality" = "scalar",
      "fields" = {
        "assignee_ref" = {
          "cardinality" = "scalar",
        },
      },
      "forbidden" = ["intended_updated_user_ref"],
    },
    "event.ecspect.user_source_observation" = {
      "cardinality" = "array",
      "fields" = {
        "context" = ecspect_shared_25,
        "user" = {
          "cardinality" = "scalar",
          "fields" = {
            "uid_ref" = {
              "cardinality" = "scalar",
            },
            "alternate_uid_ref" = {
              "cardinality" = "scalar",
            },
            "numeric_uid_ref" = {
              "cardinality" = "scalar",
            },
            "name_ref" = {
              "cardinality" = "scalar",
            },
            "domain_ref" = {
              "cardinality" = "scalar",
            },
            "email_ref" = {
              "cardinality" = "scalar",
            },
            "full_name_ref" = {
              "cardinality" = "scalar",
            },
            "display_name_ref" = {
              "cardinality" = "scalar",
            },
            "type_kind_ref" = {
              "cardinality" = "scalar",
            },
            "type_label_ref" = {
              "cardinality" = "scalar",
            },
            "risk_level_ref" = {
              "cardinality" = "scalar",
            },
            "risk_label_ref" = {
              "cardinality" = "scalar",
            },
            "account_identity_ref" = {
              "cardinality" = "scalar",
            },
            "user_ref" = {
              "cardinality" = "scalar",
            },
            "binding" = {
              "cardinality" = "scalar",
              "allowed_values" = ["native_user", "observed_identifiers", "changed_user", "endpoint_user", "manager_user"],
            },
            "mfa_device_assigned" = {
              "cardinality" = "scalar",
            },
            "phone_number" = {
              "cardinality" = "scalar",
            },
            "forward_address" = {
              "cardinality" = "scalar",
              "lexical" = "ocsf_email",
            },
            "unmapped_type_code" = ecspect_shared_106,
            "unmapped_risk_code" = ecspect_shared_108,
            "organization_ref" = {
              "cardinality" = "scalar",
            },
            "credential_uid_ref" = {
              "cardinality" = "scalar",
            },
            "programmatic_credential_refs" = {
              "cardinality" = "array",
            },
            "account" = {
              "cardinality" = "scalar",
              "fields" = {
                "identity_layout" = {
                  "cardinality" = "scalar",
                },
              },
              "variant" = {
                "field" = "identity_layout",
                "required" = true,
                "cases" = {
                  "associated_organization" = {
                    "fields" = {
                      "organization_ref" = ecspect_shared_25,
                    },
                    "forbidden" = ["cloud_account_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_account" = {
                    "fields" = {
                      "cloud_account_ref" = ecspect_shared_25,
                    },
                    "forbidden" = ["organization_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_project" = {
                    "fields" = {
                      "cloud_project_ref" = ecspect_shared_25,
                    },
                    "forbidden" = ["organization_ref", "cloud_account_ref"],
                  },
                },
              },
            },
            "directory" = {
              "cardinality" = "scalar",
              "fields" = {
                "cost_center" = {
                  "cardinality" = "scalar",
                },
                "created_time_dt" = ecspect_shared_26,
                "deleted_time_dt" = ecspect_shared_26,
                "department" = {
                  "cardinality" = "scalar",
                },
                "given_name" = {
                  "cardinality" = "scalar",
                },
                "hire_time_dt" = ecspect_shared_26,
                "job_title" = {
                  "cardinality" = "scalar",
                },
                "labels" = {
                  "cardinality" = "array",
                },
                "last_login_time_dt" = ecspect_shared_26,
                "leave_time_dt" = ecspect_shared_26,
                "modified_time_dt" = ecspect_shared_26,
                "office_location" = {
                  "cardinality" = "scalar",
                },
                "phone_number" = {
                  "cardinality" = "scalar",
                },
                "surname" = {
                  "cardinality" = "scalar",
                },
                "tags" = {
                  "cardinality" = "array",
                  "fields" = {
                    "key" = ecspect_shared_25,
                    "value" = ecspect_shared_76,
                    "values" = ecspect_shared_87,
                  },
                  "any_of" = ecspect_shared_105,
                },
                "common_name" = {
                  "cardinality" = "scalar",
                },
                "location_observation" = actual_location_component.body,
                "location" = {
                  "cardinality" = "scalar",
                  "fields" = {
                    "location_provider" = ecspect_shared_76,
                    "is_on_premises" = ecspect_shared_76,
                    "isp_name" = ecspect_shared_76,
                    "geodetic_altitude" = ecspect_shared_76,
                    "pressure_altitude" = ecspect_shared_76,
                    "geodetic_vertical_accuracy" = ecspect_shared_76,
                    "horizontal_accuracy" = ecspect_shared_76,
                    "partial_coordinates" = ecspect_shared_29,
                  },
                },
                "created_time_millis" = {
                  "cardinality" = "scalar",
                },
                "deleted_time_millis" = {
                  "cardinality" = "scalar",
                },
                "hire_time_millis" = {
                  "cardinality" = "scalar",
                },
                "last_login_time_millis" = {
                  "cardinality" = "scalar",
                },
                "leave_time_millis" = {
                  "cardinality" = "scalar",
                },
                "modified_time_millis" = {
                  "cardinality" = "scalar",
                },
              },
              "not_together" = actual_location_component.source_slot_exclusions.directory,
            },
            "directory_employee_uid_ref" = {
              "cardinality" = "scalar",
            },
            "directory_distinguished_name_ref" = {
              "cardinality" = "scalar",
            },
            "directory_display_name_ref" = {
              "cardinality" = "scalar",
            },
            "directory_email_refs" = {
              "cardinality" = "array",
            },
            "directory_manager_relation_ref" = {
              "cardinality" = "scalar",
            },
            "directory_supervision_ref" = {
              "cardinality" = "scalar",
            },
            "risk_static_score_ref" = {
              "cardinality" = "scalar",
            },
            "risk_calculated_score_ref" = {
              "cardinality" = "scalar",
            },
            "risk_static_score_norm_ref" = {
              "cardinality" = "scalar",
            },
            "risk_calculated_score_norm_ref" = {
              "cardinality" = "scalar",
            },
          },
          "variant" = {
            "field" = "binding",
            "required" = true,
            "cases" = {
              "native_user" = {
                "fields" = {
                  "groups" = {
                    "cardinality" = "array",
                    "fields" = {
                      "group_ref" = ecspect_shared_25,
                      "privilege_refs" = ecspect_shared_87,
                    },
                  },
                },
                "forbidden" = ecspect_shared_114,
              },
              "observed_identifiers" = {
                "fields" = {
                  "groups" = {
                    "cardinality" = "array",
                    "fields" = {
                      "group_ref" = ecspect_shared_25,
                      "privilege_refs" = ecspect_shared_93,
                    },
                  },
                  "directory_email_refs" = ecspect_shared_87,
                },
                "forbidden" = [
                  "user_ref",
                  "domain_ref",
                  "type_kind_ref",
                  "type_label_ref",
                  "risk_level_ref",
                  "risk_label_ref",
                  "account_identity_ref",
                  "directory_manager_relation_ref",
                  "directory_supervision_ref",
                  "risk_static_score_ref",
                  "risk_calculated_score_ref",
                  "risk_static_score_norm_ref",
                  "risk_calculated_score_norm_ref",
                ],
              },
              "changed_user" = {
                "fields" = {
                  "groups" = {
                    "cardinality" = "array",
                    "fields" = {
                      "group_ref" = ecspect_shared_25,
                      "privilege_refs" = ecspect_shared_87,
                    },
                  },
                },
                "forbidden" = ecspect_shared_114,
              },
              "endpoint_user" = {
                "fields" = {
                  "groups" = {
                    "cardinality" = "array",
                    "fields" = {
                      "group_ref" = ecspect_shared_25,
                      "privilege_refs" = ecspect_shared_93,
                    },
                  },
                },
                "forbidden" = [
                  "account_identity_ref",
                  "directory_manager_relation_ref",
                  "display_name_ref",
                  "type_kind_ref",
                  "type_label_ref",
                  "risk_level_ref",
                  "risk_label_ref",
                  "directory_display_name_ref",
                  "directory_supervision_ref",
                  "risk_static_score_ref",
                  "risk_calculated_score_ref",
                  "risk_static_score_norm_ref",
                  "risk_calculated_score_norm_ref",
                ],
              },
              "manager_user" = {
                "fields" = {
                  "groups" = {
                    "cardinality" = "array",
                    "fields" = {
                      "group_ref" = ecspect_shared_25,
                      "privilege_refs" = ecspect_shared_87,
                    },
                  },
                  "directory_supervision_ref" = ecspect_shared_25,
                },
                "forbidden" = ["directory_manager_relation_ref"],
              },
            },
          },
          "any_of" = [
            ["uid_ref"],
            ["name_ref"],
            ["account"],
            ["account_identity_ref"],
          ],
          "dependent_any_of" = {
            "numeric_uid_ref" = [
              ["uid_ref"],
            ],
          },
          "not_together" = [
            ["type_kind_ref", "unmapped_type_code"],
            ["risk_level_ref", "unmapped_risk_code"],
            ["account_identity_ref", "account"],
            ["risk_static_score_ref", "risk_calculated_score_ref"],
            ["risk_static_score_ref", "risk_static_score_norm_ref"],
            ["risk_static_score_ref", "risk_calculated_score_norm_ref"],
            ["risk_calculated_score_ref", "risk_static_score_norm_ref"],
            ["risk_calculated_score_ref", "risk_calculated_score_norm_ref"],
            ["risk_static_score_norm_ref", "risk_calculated_score_norm_ref"],
          ],
          "dependent_values" = [
            {
              "field" = "binding",
              "equals" = "native_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
            {
              "field" = "binding",
              "equals" = "changed_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
            {
              "field" = "binding",
              "equals" = "endpoint_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
            {
              "field" = "binding",
              "equals" = "manager_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
          ],
          "required" = true,
          "forbidden" = [
            "desired_uid_ref",
            "desired_alternate_uid_ref",
            "desired_numeric_uid_ref",
            "desired_name_ref",
            "desired_domain",
            "desired_email",
            "desired_full_name",
            "desired_display_name",
            "desired_type_kind",
            "desired_type_label",
            "desired_risk_level",
            "desired_risk_label",
            "desired_risk_score",
            "desired_risk_score_decimal",
            "desired_group_refs",
          ],
        },
        "parent_ref" = ecspect_shared_25,
        "directory_manager_ref" = {
          "cardinality" = "scalar",
        },
        "related_manager_ref" = {
          "cardinality" = "scalar",
        },
      },
      "variant" = {
        "field" = "context",
        "required" = true,
        "cases" = {
          "iam_accessor" = ecspect_shared_40,
          "affected_code_owner" = ecspect_shared_40,
          "application_owner" = ecspect_shared_40,
          "device_owner" = ecspect_shared_40,
          "endpoint_owner" = ecspect_shared_40,
          "evidence_user" = ecspect_shared_40,
          "file_accessor" = ecspect_shared_40,
          "file_creator" = ecspect_shared_40,
          "file_modifier" = ecspect_shared_40,
          "file_owner" = ecspect_shared_40,
          "finding_assignee" = ecspect_shared_40,
          "osint_creator" = ecspect_shared_40,
          "resource_owner" = ecspect_shared_40,
          "resource_user" = ecspect_shared_40,
          "bucket_owner" = ecspect_shared_40,
          "note_owner" = ecspect_shared_40,
          "proxy_owner" = ecspect_shared_40,
          "directory_manager" = {
            "fields" = {
              "user.binding" = {
                "cardinality" = "scalar",
                "allowed_values" = ["manager_user"],
                "required" = true,
              },
              "user.directory_supervision_ref" = ecspect_shared_25,
            },
          },
          "related_manager" = {
            "fields" = {
              "user.binding" = {
                "cardinality" = "scalar",
                "allowed_values" = ["observed_identifiers"],
                "required" = true,
              },
            },
          },
        },
      },
      "not_together" = [
        ["related_manager_ref", "directory_manager_ref"],
      ],
    },
  },
  "if_present" = {
    "event.ecspect.user_source_observation" = {
      "fields" = {
        "event.ecspect.user_source_observation" = {
          "cardinality" = "array",
          "fields" = {
            "related_manager_ref" = {
              "cardinality" = "scalar",
            },
            "user.directory_manager_relation_ref" = {
              "cardinality" = "scalar",
            },
          },
          "not_together" = [
            ["related_manager_ref", "user.directory_manager_relation_ref"],
          ],
        },
      },
    },
  },
  "record_trees" = {
    "source_user_occurrences" = {
      "nodes" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = {
          "cases" = [
            "iam_accessor",
            "affected_code_owner",
            "application_owner",
            "device_owner",
            "endpoint_owner",
            "evidence_user",
            "file_accessor",
            "file_creator",
            "file_modifier",
            "file_owner",
            "finding_assignee",
            "osint_creator",
            "resource_owner",
            "resource_user",
            "bucket_owner",
            "note_owner",
            "proxy_owner",
            "directory_manager",
            "related_manager",
          ],
        },
      },
      "roots" = [
        {
          "source" = {
            "root" = "event.ecspect.access_analysis",
            "descend" = [{"field" = "accessors", "variant" = "source_observation"}, {"field" = "user_observation_ref"}],
          },
        },
        {
          "source" = {
            "root" = "ecspect.target.host_observation",
            "descend" = ecspect_shared_99,
          },
        },
        {
          "source" = {
            "root" = "ecspect.target.endpoint_observation",
            "descend" = ecspect_shared_99,
          },
        },
        {
          "source" = {
            "root" = "ecspect.target.finding_evidence",
            "descend" = [
              {
                "field" = "user_source_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_77,
            "descend" = [
              ecspect_shared_59,
              {
                "field" = "owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_77,
            "descend" = [
              ecspect_shared_59,
              {
                "field" = "accessor_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_77,
            "descend" = [
              ecspect_shared_59,
              {
                "field" = "creator_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_77,
            "descend" = [
              ecspect_shared_59,
              {
                "field" = "modifier_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = {
              "cases" = ["source_file"],
              "untagged" = true,
            },
            "descend" = [
              ecspect_shared_59,
              {
                "field" = "affected_code_owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.indicator",
            "descend" = [
              {
                "field" = "file",
              },
              ecspect_shared_59,
              {
                "field" = "owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.indicator",
            "descend" = [
              {
                "field" = "file",
              },
              ecspect_shared_59,
              {
                "field" = "accessor_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.indicator",
            "descend" = [
              {
                "field" = "file",
              },
              ecspect_shared_59,
              {
                "field" = "creator_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.indicator",
            "descend" = [
              {
                "field" = "file",
              },
              ecspect_shared_59,
              {
                "field" = "modifier_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.indicator",
            "descend" = [
              ecspect_shared_113,
              {
                "field" = "creator_user_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.enrichments",
            "descend" = [
              {
                "field" = "indicator",
              },
              {
                "field" = "file",
              },
              ecspect_shared_59,
              {
                "field" = "owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.enrichments",
            "descend" = [
              {
                "field" = "indicator",
              },
              {
                "field" = "file",
              },
              ecspect_shared_59,
              {
                "field" = "accessor_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.enrichments",
            "descend" = [
              {
                "field" = "indicator",
              },
              {
                "field" = "file",
              },
              ecspect_shared_59,
              {
                "field" = "creator_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.enrichments",
            "descend" = [
              {
                "field" = "indicator",
              },
              {
                "field" = "file",
              },
              ecspect_shared_59,
              {
                "field" = "modifier_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.enrichments",
            "descend" = [
              {
                "field" = "indicator",
              },
              ecspect_shared_113,
              {
                "field" = "creator_user_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "entity.target",
            "variant" = "application",
            "descend" = [
              {
                "field" = "ecspect.user_sources.application_owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "entity.target",
            "variant" = {
              "cases" = ["resource", "databucket"],
            },
            "descend" = ecspect_shared_94,
          },
        },
        {
          "source" = {
            "root" = "entity.target",
            "variant" = "resource",
            "descend" = ecspect_shared_95,
          },
        },
        {
          "source" = ecspect_shared_85,
        },
        {
          "source" = {
            "root" = "cloud.target",
            "variant" = "resource_details",
            "descend" = ecspect_shared_94,
          },
        },
        {
          "source" = {
            "root" = "cloud.target",
            "variant" = "resource_details",
            "descend" = ecspect_shared_95,
          },
        },
        {
          "source" = {
            "root" = "cloud.target",
            "variant" = "databucket",
            "descend" = [
              {
                "field" = "ecspect.user_sources.bucket_owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "event.ecspect.note_observation",
            "descend" = ecspect_shared_101,
          },
        },
        {
          "source" = {
            "root" = "related",
            "variant" = "proxy_address",
            "descend" = [
              {
                "field" = "ecspect.proxy.owner_user_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "event.ecspect.actor_observation",
            "descend" = [
              {
                "field" = "user",
              },
              ecspect_shared_103,
            ],
          },
        },
        {
          "source" = {
            "root" = "process",
            "descend" = [
              {
                "field" = "ecspect.user",
              },
              ecspect_shared_103,
            ],
          },
        },
        {
          "source" = {
            "root" = "process",
            "descend" = [
              {
                "field" = "parent",
              },
              {
                "field" = "ecspect.user",
              },
              ecspect_shared_103,
            ],
          },
        },
        {
          "source" = {
            "root" = "event.ecspect.application_observation",
            "descend" = ecspect_shared_101,
          },
        },
        {
          "source" = {
            "root" = "event.ecspect.actor_observation",
            "descend" = [
              {
                "field" = "user",
              },
              ecspect_shared_104,
            ],
          },
        },
        {
          "source" = {
            "root" = "process",
            "descend" = [
              {
                "field" = "ecspect.user",
              },
              ecspect_shared_104,
            ],
          },
        },
        {
          "source" = {
            "root" = "process",
            "descend" = [
              {
                "field" = "parent",
              },
              {
                "field" = "ecspect.user",
              },
              ecspect_shared_104,
            ],
          },
        },
      ],
      "children" = {
        "directory_manager_ref" = {
          "variant" = "directory_manager",
        },
        "related_manager_ref" = {
          "variant" = "related_manager",
        },
      },
    },
  },
  "record_references" = c.fields {
    actual_location = std.record.map (fun name rule => rule & {
      target | force = finding_location.rebase_finding_geo_target rule.target,
    }) actual_location_component.record_references,
    legacy = {
    "source_user_root_assignee_ref" = {
      "source" = ecspect_shared_85,
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "finding_assignee",
      },
      "within" = ecspect_shared_100,
    },
    "source_process_user_native_user_owner" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = ecspect_shared_58,
    },
    "source_process_user_native_user_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_6,
    },
    "source_process_user_native_user_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_6,
    },
    "source_process_user_native_user_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.id",
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "alternatives" = [
          {
            "root" = "user.target",
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
            "descend" = ecspect_shared_11,
          },
          {
            "root" = "user.effective",
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
            "descend" = ecspect_shared_11,
          },
        ],
      },
      "within" = ecspect_shared_6,
    },
    "source_process_user_native_user_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_39,
      "within" = ecspect_shared_68,
    },
    "source_process_user_native_user_type_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = ecspect_shared_14,
      "within" = ecspect_shared_46,
    },
    "source_process_user_native_user_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_34,
      "within" = ecspect_shared_46,
    },
    "source_process_user_native_user_risk_level_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = ecspect_shared_13,
      "within" = ecspect_shared_45,
    },
    "source_process_user_native_user_risk_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "risk_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_33,
      "within" = ecspect_shared_45,
    },
    "source_process_user_native_user_permissions" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = ecspect_shared_31,
      "within" = ecspect_shared_78,
    },
    # LDAP names and identifiers observed in the event need no native user role.
    "source_process_user_observed_identifiers_directory_employee_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ecspect_shared_42, {
          "field" = "directory_employee_uid_ref",
        }],
      },
      "target" = ecspect_shared_30,
    },
    "source_process_user_observed_identifiers_directory_distinguished_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ecspect_shared_42, ecspect_shared_92],
      },
      "target" = ecspect_shared_30,
    },
    "source_process_user_observed_identifiers_directory_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ecspect_shared_42, {
          "field" = "directory_display_name_ref",
        }],
      },
      "target" = ecspect_shared_30,
    },
    "source_process_user_observed_identifiers_directory_email_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ecspect_shared_42, {
          "field" = "directory_email_refs",
        }],
      },
      "target" = {
        "root" = "related",
        "descend" = [{
          "field" = "user",
        }],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
      },
    },
    "source_process_user_observed_identifiers_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_42,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_30,
    },
    "source_process_user_observed_identifiers_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_42,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_30,
    },
    "source_process_user_observed_identifiers_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_42,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_60,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
    },
    "source_process_user_observed_identifiers_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_42,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_30,
    },
    "source_process_user_observed_identifiers_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_42,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_30,
    },
    "source_process_user_observed_identifiers_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_42,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_30,
    },
    "source_process_user_observed_identifiers_email_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_42,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_60,
        "value_type" = "string",
        "predicates" = {"lexical" = "ocsf_email"},
      },
    },
    "source_process_user_observed_identifiers_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_42,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "variant" = "process_user_group",
      },
    },
    "source_process_user_organization" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
          },
          {
            "field" = "organization_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_organization",
      },
    },
    "source_process_user_credential_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
          },
          {
            "field" = "credential_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_112,
    },
    "source_process_user_programmatic_credential_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
          },
          {
            "field" = "programmatic_credential_refs",
          },
        ],
      },
      "target" = ecspect_shared_112,
    },
    "source_process_user_account_organization" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
          },
          {
            "field" = "account",
            "variant" = "associated_organization",
          },
          {
            "field" = "organization_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
      },
    },
    "source_process_user_account_cloud_account" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
          },
          {
            "field" = "account",
            "variant" = "associated_cloud_account",
          },
          {
            "field" = "cloud_account_ref",
          },
        ],
      },
      "target" = ecspect_shared_83,
      "requires" = ["ecspect.account.identity_layout"],
    },
    "source_process_user_account_cloud_project" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
          },
          {
            "field" = "account",
            "variant" = "associated_cloud_project",
          },
          {
            "field" = "cloud_project_ref",
          },
        ],
      },
      "target" = ecspect_shared_83,
      "requires" = ["ecspect.project_account.identity_layout"],
    },
    "source_process_user_native_user_domain_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = ecspect_shared_37,
      "within" = ecspect_shared_65,
    },
    "source_process_user_native_user_email_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_38,
    },
    "source_process_user_native_user_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_35,
      "within" = ecspect_shared_63,
    },
    "source_process_user_native_user_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_8,
      "within" = ecspect_shared_44,
    },
    "source_process_user_native_user_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = ecspect_shared_43,
      "within" = ecspect_shared_67,
    },
    "source_process_user_directory_employee_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_97,
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_6,
    },
    "source_process_user_directory_distinguished_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_92,
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_6,
    },
    "source_process_user_directory_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_109,
        ],
      },
      "target" = ecspect_shared_8,
      "within" = ecspect_shared_44,
    },
    "source_process_user_directory_email_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_38,
    },
    "source_process_user_native_user_owner_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
      },
    },
    "source_process_user_native_user_uid_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_11,
        "value_type" = "string",
      },
      "within" = ecspect_shared_6,
    },
    "source_process_user_native_user_alternate_uid_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_11,
        "value_type" = "string",
      },
      "within" = ecspect_shared_6,
    },
    "source_process_user_native_user_numeric_uid_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_11,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_6,
    },
    "source_process_user_native_user_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_75,
        "value_type" = "string",
      },
      "within" = ecspect_shared_68,
    },
    "source_process_user_native_user_type_kind_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_51,
        "value_type" = "string",
        "predicates" = ecspect_shared_57,
      },
      "within" = ecspect_shared_46,
    },
    "source_process_user_native_user_type_label_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_51,
        "value_type" = "string",
      },
      "within" = ecspect_shared_46,
    },
    "source_process_user_native_user_risk_level_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_49,
        "value_type" = "string",
        "predicates" = ecspect_shared_56,
      },
      "within" = ecspect_shared_45,
    },
    "source_process_user_native_user_risk_label_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "risk_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_49,
        "value_type" = "string",
      },
      "within" = ecspect_shared_45,
    },
    "source_process_user_native_user_permissions_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = [
          {
            "field" = "entity.attributes.permissions",
          },
        ],
        "value_type" = "string",
      },
      "within" = ecspect_shared_78,
    },
    "source_process_user_native_user_domain_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_71,
        "value_type" = "string",
      },
      "within" = ecspect_shared_65,
    },
    "source_process_user_native_user_email_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_41,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
      },
      "within" = ecspect_shared_38,
    },
    "source_process_user_native_user_full_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_66,
        "value_type" = "string",
      },
      "within" = ecspect_shared_63,
    },
    "source_process_user_native_user_display_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_47,
        "value_type" = "string",
      },
      "within" = ecspect_shared_44,
    },
    "source_process_user_native_user_groups_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_72,
      },
      "within" = ecspect_shared_67,
    },
    "source_process_user_directory_employee_uid_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_97,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_11,
        "value_type" = "string",
      },
      "within" = ecspect_shared_6,
    },
    "source_process_user_directory_distinguished_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_92,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_11,
        "value_type" = "string",
      },
      "within" = ecspect_shared_6,
    },
    "source_process_user_directory_display_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_109,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_47,
        "value_type" = "string",
      },
      "within" = ecspect_shared_44,
    },
    "source_process_user_directory_email_refs_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_41,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
      },
      "within" = ecspect_shared_38,
    },
    "source_process_user_native_user_owner_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_60,
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_60,
          },
          {
            "root" = "client.user",
          },
          {
            "root" = "server.user",
          },
        ],
      },
    },
    "source_process_user_native_user_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_6,
    },
    "source_process_user_native_user_alternate_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_6,
    },
    "source_process_user_native_user_numeric_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_27,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_27,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_11,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_11,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
        ],
      },
      "within" = ecspect_shared_6,
    },
    "source_process_user_native_user_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_90,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_90,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_75,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_75,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_68,
    },
    "source_process_user_native_user_domain_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_88,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_88,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_71,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_71,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_65,
    },
    "source_process_user_native_user_email_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = ecspect_shared_7,
      "within" = ecspect_shared_38,
    },
    "source_process_user_native_user_full_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_86,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_86,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_66,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_66,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_63,
    },
    "source_process_user_native_user_groups_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_89,
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_89,
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_72,
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_72,
          },
        ],
      },
      "within" = ecspect_shared_67,
    },
    "source_process_user_directory_employee_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          ecspect_shared_97,
        ],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_6,
    },
    "source_process_user_directory_distinguished_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          ecspect_shared_92,
        ],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_6,
    },
    "source_process_user_directory_email_refs_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_48,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = ecspect_shared_7,
      "within" = ecspect_shared_38,
    },
    "source_user_proxy_owner_parent" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "proxy_owner",
        "descend" = [
          {
            "field" = "parent_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "variant" = "proxy_address",
      },
    },
    "manager_source_process_user_native_user_owner" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = ecspect_shared_58,
    },
    "manager_source_process_user_native_user_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_6,
    },
    "manager_source_process_user_native_user_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_6,
    },
    "manager_source_process_user_native_user_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.id",
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "alternatives" = [
          {
            "root" = "user.target",
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
            "descend" = ecspect_shared_11,
          },
          {
            "root" = "user.effective",
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
            "descend" = ecspect_shared_11,
          },
        ],
      },
      "within" = ecspect_shared_6,
    },
    "manager_source_process_user_native_user_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_39,
      "within" = ecspect_shared_68,
    },
    "manager_source_process_user_native_user_type_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = ecspect_shared_14,
      "within" = ecspect_shared_46,
    },
    "manager_source_process_user_native_user_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_34,
      "within" = ecspect_shared_46,
    },
    "manager_source_process_user_native_user_risk_level_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = ecspect_shared_13,
      "within" = ecspect_shared_45,
    },
    "manager_source_process_user_native_user_risk_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "risk_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_33,
      "within" = ecspect_shared_45,
    },
    "manager_source_process_user_native_user_permissions" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = ecspect_shared_31,
      "within" = ecspect_shared_78,
    },
    "manager_source_process_user_native_user_domain_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = ecspect_shared_37,
      "within" = ecspect_shared_65,
    },
    "manager_source_process_user_native_user_email_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_38,
    },
    "manager_source_process_user_native_user_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_35,
      "within" = ecspect_shared_63,
    },
    "manager_source_process_user_native_user_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_8,
      "within" = ecspect_shared_44,
    },
    "manager_source_process_user_native_user_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = ecspect_shared_43,
      "within" = ecspect_shared_67,
    },
    "manager_source_process_user_directory_employee_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_97,
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_6,
    },
    "manager_source_process_user_directory_distinguished_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_92,
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_6,
    },
    "manager_source_process_user_directory_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_109,
        ],
      },
      "target" = ecspect_shared_8,
      "within" = ecspect_shared_44,
    },
    "manager_source_process_user_directory_email_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_38,
    },
    "manager_source_process_user_native_user_account_identity_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "account_identity_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_98,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_98,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "user_ref",
        "depth" = 1,
        "target_field" = "ecspect.account.identity_layout",
      },
    },
    "source_user_directory_manager" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "directory_manager_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "directory_manager",
      },
      "within" = ecspect_shared_100,
      "mirror" = {
        "source_reference" = "user.user_ref",
        "target_reference" = "user.user_ref",
        "source" = {
          "root" = "user",
          "alternatives" = [
            {
              "root" = "user.target",
            },
            {
              "root" = "user.effective",
            },
            {
              "root" = "source",
              "descend" = ecspect_shared_60,
            },
            {
              "root" = "destination",
              "descend" = ecspect_shared_60,
            },
            {
              "root" = "client.user",
            },
            {
              "root" = "server.user",
            },
          ],
        },
        "target" = ecspect_shared_58,
        "field" = "entity.relationships.supervises.user",
        "fields" = ["id", "name", "domain", "email"],
        "projection_reference" = "user.directory_supervision_ref",
      },
    },
    "source_user_directory_supervision" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "directory_manager",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "directory_supervision_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.entity.relationships.supervises.user",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_96,
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_96,
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 1,
        "field" = "user_ref",
        "target_field" = "entity.relationships.supervises.user",
      },
    },
    "source_process_user_native_user_risk_static_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = ecspect_shared_19,
      "within" = ecspect_shared_82,
    },
    "source_process_user_native_user_risk_calculated_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_111,
        ],
      },
      "target" = ecspect_shared_18,
      "within" = ecspect_shared_81,
    },
    "source_process_user_native_user_risk_static_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_110,
        ],
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_80,
    },
    "source_process_user_native_user_risk_calculated_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_107,
        ],
      },
      "target" = ecspect_shared_15,
      "within" = ecspect_shared_79,
    },
    "source_process_user_native_user_risk_static_score_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = [
          {
            "field" = "risk.static_score",
          },
        ],
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = ecspect_shared_82,
    },
    "source_process_user_native_user_risk_calculated_score_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_111,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = [
          {
            "field" = "risk.calculated_score",
          },
        ],
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = ecspect_shared_81,
    },
    "source_process_user_native_user_risk_static_score_norm_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_110,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = [
          {
            "field" = "risk.static_score_norm",
          },
        ],
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = ecspect_shared_80,
    },
    "source_process_user_native_user_risk_calculated_score_norm_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_107,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = [
          {
            "field" = "risk.calculated_score_norm",
          },
        ],
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = ecspect_shared_79,
    },
    "manager_source_process_user_native_user_risk_static_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = ecspect_shared_19,
      "within" = ecspect_shared_82,
    },
    "manager_source_process_user_native_user_risk_calculated_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_111,
        ],
      },
      "target" = ecspect_shared_18,
      "within" = ecspect_shared_81,
    },
    "manager_source_process_user_native_user_risk_static_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_110,
        ],
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_80,
    },
    "manager_source_process_user_native_user_risk_calculated_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_107,
        ],
      },
      "target" = ecspect_shared_15,
      "within" = ecspect_shared_79,
    },
    "source_user_related_manager" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "related_manager_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "related_manager",
      },
      "within" = ecspect_shared_100,
    },
  }},
}
in
# Add bounded position checks beside the original typed/predicate/owner rules.
# Predicates remain authoritative on the original companion, including decimals.
let clean_target = fun endpoint =>
  if std.record.has_field "predicates" endpoint then std.record.remove "predicates" endpoint else endpoint
in
let native_cases = fun cases_table => std.array.map (fun entry =>
  if std.is_record entry.selectors."ecspect.identity.layout"
  then entry & {selection = "untagged_field"} else entry
) cases_table
in
let selection = fun name cases_table =>
  let rule = std.record.get name body.record_references in {
    source = rule.source,
    target = clean_target rule.target & (if std.record.has_field "alternatives" rule.target then {
      alternatives | force = std.array.map clean_target rule.target.alternatives,
    } else {}),
    within = {kind = "source_ancestor_selection", field = "user_ref", depth = 1, cases = native_cases cases_table},
  }
in
(std.record.remove "record_references" body) & {
  record_references = c.fields {original = body.record_references, positions = {
    "source_process_user_native_user_uid_ref_selection" = selection "source_process_user_native_user_uid_ref" role_cases.user_uid,
    "source_process_user_native_user_alternate_uid_ref_selection" = selection "source_process_user_native_user_alternate_uid_ref" role_cases.user_alternate_uid,
    "source_process_user_native_user_numeric_uid_ref_selection" = selection "source_process_user_native_user_numeric_uid_ref" role_cases.user_numeric_uid,
    "manager_source_process_user_native_user_uid_ref_selection" = selection "manager_source_process_user_native_user_uid_ref" role_cases.user_uid,
    "manager_source_process_user_native_user_alternate_uid_ref_selection" = selection "manager_source_process_user_native_user_alternate_uid_ref" role_cases.user_alternate_uid,
    "manager_source_process_user_native_user_numeric_uid_ref_selection" = selection "manager_source_process_user_native_user_numeric_uid_ref" role_cases.user_numeric_uid,
  }},
}

),
  source_user_process_roots = source_users.source_tree_roots,
  # The single complete qualified user body, consumed only by explicit callers.
  native_user_view = {
      "fields" = {
        "id" = {},
        "name" = {},
        "domain" = {},
        "email" = {},
        "full_name" = {},
        "ecspect.directory" = {
          "cardinality" = "scalar",
          "not_together" = [
            ["created_time_dt", "created_time_dt_text"],
            ["deleted_time_dt", "deleted_time_dt_text"],
            ["hire_time_dt", "hire_time_dt_text"],
            ["last_login_time_dt", "last_login_time_dt_text"],
            ["leave_time_dt", "leave_time_dt_text"],
            ["modified_time_dt", "modified_time_dt_text"],
          ],
          "fields" = {
            "created_time_dt_text" = ecspect_shared_26,
            "deleted_time_dt_text" = ecspect_shared_26,
            "hire_time_dt_text" = ecspect_shared_26,
            "last_login_time_dt_text" = ecspect_shared_26,
            "leave_time_dt_text" = ecspect_shared_26,
            "modified_time_dt_text" = ecspect_shared_26,
            "cost_center" = {
              "cardinality" = "scalar",
            },
            "created_time" = {
              "cardinality" = "scalar",
            },
            "created_time_dt" = {
              "cardinality" = "scalar",
            },
            "deleted_time" = {
              "cardinality" = "scalar",
            },
            "deleted_time_dt" = {
              "cardinality" = "scalar",
            },
            "department" = {
              "cardinality" = "scalar",
            },
            "given_name" = {
              "cardinality" = "scalar",
            },
            "hire_time" = {
              "cardinality" = "scalar",
            },
            "hire_time_dt" = {
              "cardinality" = "scalar",
            },
            "job_title" = {
              "cardinality" = "scalar",
            },
            "labels" = {
              "cardinality" = "array",
            },
            "last_login_time" = {
              "cardinality" = "scalar",
            },
            "last_login_time_dt" = {
              "cardinality" = "scalar",
            },
            "leave_time" = {
              "cardinality" = "scalar",
            },
            "leave_time_dt" = {
              "cardinality" = "scalar",
            },
            "modified_time" = {
              "cardinality" = "scalar",
            },
            "modified_time_dt" = {
              "cardinality" = "scalar",
            },
            "office_location" = {
              "cardinality" = "scalar",
            },
            "phone_number" = {
              "cardinality" = "scalar",
            },
            "surname" = {
              "cardinality" = "scalar",
            },
            "tags" = {
              "cardinality" = "array",
              "fields" = {
                "key" = ecspect_shared_25,
                "value" = {
                  "cardinality" = "scalar",
                },
                "values" = {
                  "cardinality" = "array",
                },
              },
              "any_of" = ecspect_shared_105,
            },
            "common_name" = {
              "cardinality" = "scalar",
            },
            "location" = {
              "cardinality" = "scalar",
              "fields" = {
                "provider" = {
                  "cardinality" = "scalar",
                },
                "is_on_premises" = {
                  "cardinality" = "scalar",
                },
                "isp_name" = {
                  "cardinality" = "scalar",
                },
                "geodetic_altitude" = {
                  "cardinality" = "scalar",
                },
                "pressure_altitude" = {
                  "cardinality" = "scalar",
                },
                "geodetic_vertical_accuracy" = {
                  "cardinality" = "scalar",
                },
                "horizontal_accuracy" = {
                  "cardinality" = "scalar",
                },
                "partial_coordinates" = ecspect_shared_29,
              },
            },
          },
        },
        "ecspect.identity.layout" = {
          "cardinality" = "scalar",
        },
        "group" = {
          "fields" = {
            "id" = {},
            "name" = {
              "cardinality" = "scalar",
            },
            "domain" = {
              "cardinality" = "scalar",
            },
            "ecspect.identity.layout" = {
              "cardinality" = "scalar",
            },
            "ecspect.group.description" = {
              "cardinality" = "scalar",
            },
            "ecspect.group.type" = {
              "cardinality" = "scalar",
            },
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "cardinality" = "array",
          "variant" = {
            "field" = "ecspect.identity.layout",
            "required" = false,
            "untagged" = ecspect_shared_91,
            "cases" = {
              "producer" = {
                "fields" = {
                  "id" = ecspect_shared_22,
                },
              },
              "alternate" = {
                "fields" = {
                  "id" = ecspect_shared_22,
                  "name" = ecspect_shared_84,
                },
              },
              "producer_alternate" = {
                "fields" = {
                  "id" = ecspect_shared_10,
                },
              },
              "producer_numeric" = ecspect_shared_54,
              "producer_alternate_numeric" = ecspect_shared_21,
            },
          },
        },
        "ecspect.identity.display_layout" = {
          "cardinality" = "scalar",
        },
        "ecspect.identity.email_layout" = {
          "cardinality" = "scalar",
        },
        "entity.display_name" = {},
        "ecspect.activity" = {
          "cardinality" = "scalar",
          "fields" = {
            "first_seen_time_millis" = {
              "cardinality" = "scalar",
            },
            "first_seen_time_dt" = ecspect_shared_26,
            "last_authentication_time_millis" = {
              "cardinality" = "scalar",
            },
            "last_authentication_time_dt" = ecspect_shared_26,
            "password_last_used_time_millis" = {
              "cardinality" = "scalar",
            },
            "password_last_used_time_dt" = ecspect_shared_26,
            "programmatic_credential_refs" = {
              "cardinality" = "array",
            },
          },
        },
        "entity.lifecycle.last_activity" = {
          "date_pair" = true,
        },
        "ecspect.identity.mfa_device_assigned" = {
          "cardinality" = "scalar",
        },
        "entity.sub_type" = {},
        "ecspect.identity.type_layout" = {
          "cardinality" = "scalar",
        },
        "ecspect.identity.unmapped_type_code" = ecspect_shared_106,
        "risk.static_level" = {},
        "ecspect.identity.risk_layout" = {
          "cardinality" = "scalar",
        },
        "ecspect.identity.unmapped_risk_code" = ecspect_shared_108,
        "entity.attributes.permissions" = {
          "cardinality" = "array",
        },
        "ecspect.identity.name_layout" = {
          "cardinality" = "scalar",
        },
        "ecspect.account.identity_layout" = {
          "cardinality" = "scalar",
        },
        "ecspect.account.kind" = {
          "cardinality" = "scalar",
        },
        "ecspect.account.type_label" = {
          "cardinality" = "scalar",
        },
        "ecspect.account.disabled" = {
          "cardinality" = "scalar",
        },
        "ecspect.account.locked" = {
          "cardinality" = "scalar",
        },
        "ecspect.account.on_premises_sync_enabled" = {
          "cardinality" = "scalar",
        },
        "ecspect.account.labels" = {
          "cardinality" = "array",
        },
        "ecspect.account.tags" = {
          "cardinality" = "array",
          "any_of" = [
            ["value"],
            ["values"],
          ],
          "fields" = {
            "key" = ecspect_shared_25,
            "value" = {
              "cardinality" = "scalar",
            },
            "values" = {
              "cardinality" = "array",
            },
          },
        },
        "ecspect.account.organization_ref" = {
          "cardinality" = "scalar",
        },
        "ecspect.account.cloud_account_ref" = {
          "cardinality" = "scalar",
        },
        "ecspect.account.cloud_project_ref" = {
          "cardinality" = "scalar",
        },
        "ecspect.credential.uid_ref" = {
          "cardinality" = "scalar",
        },
        "ecspect.credential.programmatic_refs" = {
          "cardinality" = "array",
        },
        "roles" = {},
        "entity.relationships.supervises.user" = {
          "cardinality" = "scalar_or_array",
          "fields" = {
            "id" = {},
            "name" = {},
            "domain" = {},
            "email" = {},
          },
        },
        "risk.static_score" = {
          "cardinality" = "native",
        },
        "risk.calculated_score" = {
          "cardinality" = "native",
        },
        "risk.static_score_norm" = ecspect_shared_102,
        "risk.calculated_score_norm" = ecspect_shared_102,
      },
      "variant" = {
        "field" = "ecspect.identity.layout",
        "required" = false,
        "untagged" = ecspect_shared_91,
        "cases" = {
          "producer" = {
            "fields" = {
              "id" = ecspect_shared_22,
            },
          },
          "alternate" = {
            "fields" = {
              "id" = ecspect_shared_22,
              "name" = {},
              "ecspect.account.identity_layout" = {},
            },
            "any_of" = ecspect_shared_62,
          },
          "producer_alternate" = {
            "fields" = {
              "id" = ecspect_shared_10,
            },
          },
          "producer_numeric" = ecspect_shared_54,
          "producer_alternate_numeric" = ecspect_shared_21,
          "employee" = {
            "fields" = {
              "id" = ecspect_shared_22,
              "name" = {},
              "ecspect.account.identity_layout" = {},
            },
            "any_of" = ecspect_shared_62,
          },
          "producer_employee" = {
            "fields" = {
              "id" = ecspect_shared_10,
            },
          },
          "alternate_employee" = {
            "fields" = {
              "id" = ecspect_shared_10,
              "name" = {},
              "ecspect.account.identity_layout" = {},
            },
            "any_of" = ecspect_shared_62,
          },
          "producer_alternate_employee" = ecspect_shared_9,
          "producer_numeric_employee" = ecspect_shared_55,
          "producer_alternate_numeric_employee" = ecspect_shared_53,
          "distinguished" = {
            "fields" = {
              "id" = ecspect_shared_22,
              "name" = {},
              "ecspect.account.identity_layout" = {},
            },
            "any_of" = ecspect_shared_62,
          },
          "producer_distinguished" = {
            "fields" = {
              "id" = ecspect_shared_10,
            },
          },
          "alternate_distinguished" = {
            "fields" = {
              "id" = ecspect_shared_10,
              "name" = {},
              "ecspect.account.identity_layout" = {},
            },
            "any_of" = ecspect_shared_62,
          },
          "producer_alternate_distinguished" = ecspect_shared_9,
          "producer_numeric_distinguished" = ecspect_shared_55,
          "producer_alternate_numeric_distinguished" = ecspect_shared_53,
          "employee_distinguished" = {
            "fields" = {
              "id" = ecspect_shared_10,
              "name" = {},
              "ecspect.account.identity_layout" = {},
            },
            "any_of" = ecspect_shared_62,
          },
          "producer_employee_distinguished" = ecspect_shared_9,
          "alternate_employee_distinguished" = {
            "fields" = {
              "id" = ecspect_shared_12,
              "name" = {},
              "ecspect.account.identity_layout" = {},
            },
            "any_of" = ecspect_shared_62,
          },
          "producer_alternate_employee_distinguished" = ecspect_shared_28,
          "producer_numeric_employee_distinguished" = ecspect_shared_52,
          "producer_alternate_numeric_employee_distinguished" = ecspect_shared_50,
          "producer_account" = {
            "fields" = {
              "id" = ecspect_shared_10,
            },
          },
          "producer_account_numeric" = ecspect_shared_21,
          "alternate_account" = {
            "fields" = {
              "id" = ecspect_shared_10,
            },
          },
          "alternate_account_numeric" = ecspect_shared_21,
          "producer_alternate_account" = ecspect_shared_9,
          "producer_alternate_account_numeric" = ecspect_shared_20,
          "producer_numeric_account" = ecspect_shared_55,
          "producer_numeric_account_numeric" = {
            "fields" = {
              "id" = {
                "required" = true,
                "cardinality" = "array",
                "keyword_tuple" = ["string", "long_decimal", "string", "long_decimal"],
              },
            },
          },
          "producer_alternate_numeric_account" = ecspect_shared_53,
          "producer_alternate_numeric_account_numeric" = {
            "fields" = {
              "id" = {
                "required" = true,
                "cardinality" = "array",
                "keyword_tuple" = ["string", "string", "long_decimal", "string", "long_decimal"],
              },
            },
          },
          "employee_account" = {
            "fields" = {
              "id" = ecspect_shared_10,
            },
          },
          "employee_account_numeric" = ecspect_shared_21,
          "producer_employee_account" = ecspect_shared_9,
          "producer_employee_account_numeric" = ecspect_shared_20,
          "alternate_employee_account" = ecspect_shared_9,
          "alternate_employee_account_numeric" = ecspect_shared_20,
          "producer_alternate_employee_account" = ecspect_shared_28,
          "producer_alternate_employee_account_numeric" = ecspect_shared_36,
          "producer_numeric_employee_account" = ecspect_shared_52,
          "producer_numeric_employee_account_numeric" = ecspect_shared_69,
          "producer_alternate_numeric_employee_account" = ecspect_shared_50,
          "producer_alternate_numeric_employee_account_numeric" = ecspect_shared_64,
          "distinguished_account" = {
            "fields" = {
              "id" = ecspect_shared_10,
            },
          },
          "distinguished_account_numeric" = ecspect_shared_21,
          "producer_distinguished_account" = ecspect_shared_9,
          "producer_distinguished_account_numeric" = ecspect_shared_20,
          "alternate_distinguished_account" = ecspect_shared_9,
          "alternate_distinguished_account_numeric" = ecspect_shared_20,
          "producer_alternate_distinguished_account" = ecspect_shared_28,
          "producer_alternate_distinguished_account_numeric" = ecspect_shared_36,
          "producer_numeric_distinguished_account" = ecspect_shared_52,
          "producer_numeric_distinguished_account_numeric" = ecspect_shared_69,
          "producer_alternate_numeric_distinguished_account" = ecspect_shared_50,
          "producer_alternate_numeric_distinguished_account_numeric" = ecspect_shared_64,
          "employee_distinguished_account" = ecspect_shared_9,
          "employee_distinguished_account_numeric" = ecspect_shared_20,
          "producer_employee_distinguished_account" = ecspect_shared_28,
          "producer_employee_distinguished_account_numeric" = ecspect_shared_36,
          "alternate_employee_distinguished_account" = ecspect_shared_28,
          "alternate_employee_distinguished_account_numeric" = ecspect_shared_36,
          "producer_alternate_employee_distinguished_account" = {
            "fields" = {
              "id" = {
                "required" = true,
                "cardinality" = "array",
                "keyword_tuple" = ["string", "string", "string", "string", "string"],
              },
            },
          },
          "producer_alternate_employee_distinguished_account_numeric" = {
            "fields" = {
              "id" = {
                "required" = true,
                "cardinality" = "array",
                "keyword_tuple" = ["string", "string", "string", "string", "string", "long_decimal"],
              },
            },
          },
          "producer_numeric_employee_distinguished_account" = {
            "fields" = {
              "id" = {
                "required" = true,
                "cardinality" = "array",
                "keyword_tuple" = ["string", "long_decimal", "string", "string", "string"],
              },
            },
          },
          "producer_numeric_employee_distinguished_account_numeric" = {
            "fields" = {
              "id" = {
                "required" = true,
                "cardinality" = "array",
                "keyword_tuple" = ["string", "long_decimal", "string", "string", "string", "long_decimal"],
              },
            },
          },
          "producer_alternate_numeric_employee_distinguished_account" = {
            "fields" = {
              "id" = {
                "required" = true,
                "cardinality" = "array",
                "keyword_tuple" = ["string", "string", "long_decimal", "string", "string", "string"],
              },
            },
          },
          "producer_alternate_numeric_employee_distinguished_account_numeric" = {
            "fields" = {
              "id" = {
                "required" = true,
                "cardinality" = "array",
                "keyword_tuple" = ["string", "string", "long_decimal", "string", "string", "string", "long_decimal"],
              },
            },
          },
          "account" = {
            "fields" = {
              "id" = ecspect_shared_22,
            },
          },
          "account_numeric" = ecspect_shared_54,
        },
      },
      "value_variants" = [
        {
          "field" = "ecspect.identity.type_layout",
          "required" = false,
          "untagged" = {
            "fields" = {
              "entity.sub_type" = {},
            },
          },
          "cases" = {
            "kind" = {
              "fields" = {
                "entity.sub_type" = {
                  "required" = true,
                  "cardinality" = "array",
                  "keyword_tuple" = [
                    ecspect_shared_57,
                  ],
                },
              },
              "forbidden" = ["ecspect.identity.unmapped_type_code"],
            },
            "label" = {
              "fields" = {
                "entity.sub_type" = ecspect_shared_22,
              },
            },
            "kind_label" = {
              "fields" = {
                "entity.sub_type" = {
                  "required" = true,
                  "cardinality" = "array",
                  "keyword_tuple" = [
                    ecspect_shared_57,
                    "string",
                  ],
                },
              },
              "forbidden" = ["ecspect.identity.unmapped_type_code"],
            },
          },
        },
        {
          "field" = "ecspect.identity.risk_layout",
          "required" = false,
          "untagged" = {
            "fields" = {
              "risk.static_level" = {},
            },
          },
          "cases" = {
            "level" = {
              "fields" = {
                "risk.static_level" = {
                  "required" = true,
                  "cardinality" = "array",
                  "keyword_tuple" = [
                    ecspect_shared_56,
                  ],
                },
              },
              "forbidden" = ["ecspect.identity.unmapped_risk_code"],
            },
            "label" = {
              "fields" = {
                "risk.static_level" = ecspect_shared_22,
              },
            },
            "level_label" = {
              "fields" = {
                "risk.static_level" = {
                  "required" = true,
                  "cardinality" = "array",
                  "keyword_tuple" = [
                    ecspect_shared_56,
                    "string",
                  ],
                },
              },
              "forbidden" = ["ecspect.identity.unmapped_risk_code"],
            },
          },
        },
        {
          "field" = "ecspect.identity.display_layout",
          "required" = false,
          "untagged" = {
            "fields" = {
              "entity.display_name" = {
                "cardinality" = "scalar",
              },
            },
          },
          "cases" = {
            "reported" = ecspect_shared_70,
            "directory" = ecspect_shared_70,
            "reported_directory" = {
              "fields" = {
                "entity.display_name" = {
                  "cardinality" = "array",
                  "required" = true,
                  "keyword_tuple" = ["string", "string"],
                },
              },
            },
            "account" = {
              "fields" = {
                "entity.display_name" = ecspect_shared_22,
                "ecspect.account.identity_layout" = ecspect_shared_61,
              },
            },
            "reported_account" = {
              "fields" = {
                "entity.display_name" = ecspect_shared_10,
                "ecspect.account.identity_layout" = ecspect_shared_61,
              },
            },
            "directory_account" = {
              "fields" = {
                "entity.display_name" = ecspect_shared_10,
                "ecspect.account.identity_layout" = ecspect_shared_61,
              },
            },
            "reported_directory_account" = {
              "fields" = {
                "entity.display_name" = ecspect_shared_12,
                "ecspect.account.identity_layout" = ecspect_shared_61,
              },
            },
          },
        },
        {
          "field" = "ecspect.identity.email_layout",
          "required" = false,
          "untagged" = {
            "fields" = {
              "email" = {
                "cardinality" = "scalar",
              },
            },
          },
          "cases" = {
            "primary" = {
              "fields" = {
                "email" = {
                  "cardinality" = "array",
                  "required" = true,
                  "lexical" = "ocsf_email",
                  "min_items" = 1,
                  "max_items" = 1,
                },
              },
            },
            "additional" = {
              "fields" = {
                "email" = {
                  "cardinality" = "array",
                  "required" = true,
                  "lexical" = "ocsf_email",
                },
              },
            },
            "primary_additional" = {
              "fields" = {
                "email" = {
                  "cardinality" = "array",
                  "required" = true,
                  "lexical" = "ocsf_email",
                  "min_items" = 1,
                },
              },
            },
          },
        },
        {
          "field" = "ecspect.identity.name_layout",
          "required" = false,
          "untagged" = {
            "fields" = {
              "name" = {
                "cardinality" = "scalar",
              },
            },
          },
          "cases" = {
            "account" = {
              "fields" = {
                "name" = ecspect_shared_22,
              },
            },
            "reported_account" = {
              "fields" = {
                "name" = ecspect_shared_10,
              },
            },
          },
        },
        {
          "field" = "ecspect.account.identity_layout",
          "required" = false,
          "untagged" = {
            "fields" = {
              "ecspect.identity.layout" = ecspect_shared_0,
            },
            "forbidden" = [
              "ecspect.identity.name_layout",
              "ecspect.account.kind",
              "ecspect.account.type_label",
              "ecspect.account.disabled",
              "ecspect.account.locked",
              "ecspect.account.on_premises_sync_enabled",
              "ecspect.account.labels",
              "ecspect.account.organization_ref",
              "ecspect.account.cloud_account_ref",
              "ecspect.account.cloud_project_ref",
            ],
          },
          "cases" = {
            "uid" = {
              "fields" = {
                "ecspect.identity.layout" = ecspect_shared_3,
              },
              "forbidden" = ecspect_shared_32,
            },
            "uid_numeric" = {
              "fields" = {
                "ecspect.identity.layout" = ecspect_shared_1,
              },
              "forbidden" = ecspect_shared_32,
            },
            "name" = {
              "fields" = {
                "ecspect.identity.layout" = ecspect_shared_0,
                "ecspect.identity.name_layout" = {
                  "required" = true,
                },
              },
              "forbidden" = ecspect_shared_73,
            },
            "uid_name" = {
              "fields" = {
                "ecspect.identity.layout" = ecspect_shared_3,
                "ecspect.identity.name_layout" = {
                  "required" = true,
                },
              },
              "forbidden" = ecspect_shared_73,
            },
            "uid_numeric_name" = {
              "fields" = {
                "ecspect.identity.layout" = ecspect_shared_1,
                "ecspect.identity.name_layout" = {
                  "required" = true,
                },
              },
              "forbidden" = ecspect_shared_73,
            },
            "display_name" = {
              "fields" = {
                "ecspect.identity.layout" = ecspect_shared_0,
                "ecspect.identity.display_layout" = ecspect_shared_74,
              },
              "forbidden" = ecspect_shared_32,
            },
            "uid_display_name" = {
              "fields" = {
                "ecspect.identity.layout" = ecspect_shared_3,
                "ecspect.identity.display_layout" = ecspect_shared_74,
              },
              "forbidden" = ecspect_shared_32,
            },
            "uid_numeric_display_name" = {
              "fields" = {
                "ecspect.identity.layout" = ecspect_shared_1,
                "ecspect.identity.display_layout" = ecspect_shared_74,
              },
              "forbidden" = ecspect_shared_32,
            },
            "associated_organization" = {
              "fields" = {
                "ecspect.account.organization_ref" = ecspect_shared_84,
                "ecspect.identity.layout" = ecspect_shared_0,
              },
              "forbidden" = [
                "ecspect.identity.name_layout",
                "ecspect.account.kind",
                "ecspect.account.type_label",
                "ecspect.account.disabled",
                "ecspect.account.locked",
                "ecspect.account.on_premises_sync_enabled",
                "ecspect.account.labels",
                "ecspect.account.cloud_account_ref",
                "ecspect.account.cloud_project_ref",
              ],
            },
            "associated_cloud_account" = {
              "fields" = {
                "ecspect.account.cloud_account_ref" = ecspect_shared_84,
                "ecspect.identity.layout" = ecspect_shared_0,
              },
              "forbidden" = [
                "ecspect.identity.name_layout",
                "ecspect.account.kind",
                "ecspect.account.type_label",
                "ecspect.account.disabled",
                "ecspect.account.locked",
                "ecspect.account.on_premises_sync_enabled",
                "ecspect.account.labels",
                "ecspect.account.organization_ref",
                "ecspect.account.cloud_project_ref",
              ],
            },
            "associated_cloud_project" = {
              "fields" = {
                "ecspect.account.cloud_project_ref" = ecspect_shared_84,
                "ecspect.identity.layout" = ecspect_shared_0,
              },
              "forbidden" = [
                "ecspect.identity.name_layout",
                "ecspect.account.kind",
                "ecspect.account.type_label",
                "ecspect.account.disabled",
                "ecspect.account.locked",
                "ecspect.account.on_premises_sync_enabled",
                "ecspect.account.labels",
                "ecspect.account.organization_ref",
                "ecspect.account.cloud_account_ref",
              ],
            },
          },
        },
      ],
      "dependent_any_of" = {
        "ecspect.account.tags" = [
          ["ecspect.account.identity_layout"],
        ],
      },
      "not_together" = [
        ["ecspect.account.organization_ref", "ecspect.account.tags"],
        ["ecspect.account.cloud_account_ref", "ecspect.account.tags"],
        ["ecspect.account.cloud_project_ref", "ecspect.account.tags"],
      ],
      "cardinality" = "scalar",
    },
  fields = {"%{process_root}" = observation},
  record_references = c.fields {
    prior = old.record_references,
    sessions = source_sessions.references {root = process_root, path = [], parent = false, body_field = "session", prefix = "finding_process_occurrence"},
    users = source_users.source_references,
    groups = source_groups.source_references,
    environment = source_environments.references,
    children = source_children.references,
    identity = {
      finding_process_occurrence_uid_slot = identity_selection "uid_ref" [
        untagged_identity, identity_case ["producer", "producer_common", "producer_numeric", "producer_common_numeric"] 0,
      ],
      finding_process_occurrence_cpid_slot = identity_selection "cpid_ref" [
        untagged_identity, identity_case ["common"] 0, identity_case ["producer_common", "producer_common_numeric"] 1,
      ],
      finding_process_occurrence_numeric_uid_slot = identity_selection "uid_numeric_ref" [
        identity_case ["producer_numeric"] 1, identity_case ["producer_common_numeric"] 2,
      ],
    },
    native = {
      finding_process_occurrence_tid = thread_reference "tid_ref" "legacy" 0,
      finding_process_occurrence_ptid = thread_reference "ptid_ref" "current" 1,
      finding_process_occurrence_terminated_time = native_reference "terminated_time_ref" "end" "number",
      finding_process_occurrence_terminated_time_dt = native_reference "terminated_time_dt_ref" "end" "date_text",
    },
  },
  record_trees = {activity_process_relationships =
    (std.record.remove "roots" old.record_trees.activity_process_relationships) & {
      roots = old.record_trees.activity_process_relationships.roots @ [{source = {
        root = "ecspect.target.finding_evidence", descend = [{field = "process_ref"}],
      }}],
    }},
  record_json_text = source_intrinsics.json_text,
  record_environment_bindings = source_environments.bindings,
}

  ),
}).ecspect_compaction_result
