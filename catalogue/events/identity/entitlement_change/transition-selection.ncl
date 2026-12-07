let ecspect_shared_2 = {"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]} in
let ecspect_shared_3 = {"forbidden"=["ecspect.network_interface","ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]} in
let ecspect_shared_4 = {"fields"={"user.ecspect.identity.layout"={"cardinality"="scalar"},"user.target"={"required"=true},"entity.target"={"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar","allowed_values"=["classification_policy","file_entity","signature_developer","certificate_identity","credential","iam_role","resource","session","security_control_scan"]}}}},"forbidden"=["event.ecspect.group_subgroup","event.ecspect.group_update"]} in
let ecspect_shared_5 = ["ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"] in
let ecspect_shared_0 = {"field"="ecspect.target.entitlement.subject","required"=false,"untagged"=ecspect_shared_4,"cases"={"user"=ecspect_shared_4,"group"={"fields"={"user.ecspect.identity.layout"={"cardinality"="scalar"},"group"={"required"=true,"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"cases"={"subgroup"={},"api_group"={},"subject_group"={},"policy_group"={}}},"presence"={"untagged"=true,"cases"=["subject_group"],"max_occurrences"=1}},"entity.target"={"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"untagged"={},"cases"={"sensor"={},"classification_policy"={},"file_entity"={},"signature_developer"={},"certificate_identity"={},"group_permissions"={},"credential"={},"ai_model"={},"session"={},"ai_agent"={},"network_interface"={},"peripheral"={},"resource"={},"databucket"={},"database"={},"data_table"={},"iam_role"={},"scim_resource"={},"sso_resource"={},"security_control_scan"={},"application"={},"script"={},"observable_advisory"={},"observable_endpoint"={},"token"={},"logical_group"={},"logical_group_snapshot"={}}},"variant_counts"={"logical_group"={"max"=0},"logical_group_snapshot"={"max"=0}}}},"forbidden"=["event.ecspect.group_update"]},"role"={"fields"={"user.ecspect.identity.layout"={"cardinality"="scalar"},"entity.target"={"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar","allowed_values"=["classification_policy","file_entity","signature_developer","certificate_identity","credential","network_interface","peripheral","iam_role","resource","session","sensor","ai_model","ai_agent","databucket","database","data_table","scim_resource","sso_resource","security_control_scan","application","script"]}},"required"=true,"variant"={"field"="ecspect.context.role","required"=false,"cases"={"classification_policy"=ecspect_shared_3,"file_entity"=ecspect_shared_3,"signature_developer"=ecspect_shared_3,"certificate_identity"=ecspect_shared_3,"credential"=ecspect_shared_3,"network_interface"={"fields"={"id"={"cardinality"="scalar"},"name"={},"sub_type"={},"raw.uid_numeric"={"cardinality"="scalar","raw_type"="long"},"ecspect.network_interface.mac"={"cardinality"="scalar"},"ecspect.network_interface.namespace"={"cardinality"="scalar"},"ecspect.network_interface.subnet_prefix"={"cardinality"="scalar"},"ecspect.network_interface.subnet_prefix_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"ecspect.network_interface.source"={"cardinality"="scalar","required"=true},"ecspect.network_interface.open_ports"={"cardinality"="array","fields"={"port"={"cardinality"="scalar","required"=true,"minimum"=0,"maximum"=65535},"protocol_name"={"cardinality"="scalar"},"protocol_num"={"cardinality"="scalar"},"protocol_num_decimal"={"cardinality"="scalar","lexical"="integer_decimal"}},"not_together"=[["protocol_num","protocol_num_decimal"]]},"ecspect.network_interface.source.uid_ref"={"cardinality"="scalar"},"ecspect.network_interface.source.name_ref"={"cardinality"="scalar"},"ecspect.network_interface.source.type_kind_ref"={"cardinality"="scalar"},"ecspect.network_interface.source.type_label_ref"={"cardinality"="scalar"},"ecspect.network_interface.source.type_unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.network_interface.source.hostname_ref"={"cardinality"="scalar"},"ecspect.network_interface.source.ip_ref"={"cardinality"="scalar"}},"any_of"=[["ecspect.network_interface.source.uid_ref"],["ecspect.network_interface.source.name_ref"],["ecspect.network_interface.source.ip_ref"],["ecspect.network_interface.mac"],["ecspect.network_interface.source.hostname_ref"]],"dependent_any_of"={"raw.uid_numeric"=[["id","ecspect.network_interface.source.uid_ref"]]},"not_together"=[["ecspect.network_interface.subnet_prefix","ecspect.network_interface.subnet_prefix_decimal"],["ecspect.network_interface.source.type_kind_ref","ecspect.network_interface.source.type_unmapped_code"]],"forbidden"=["ecspect.policy","ecspect.ai_model","ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"],"dependent_values"=[{"field"="ecspect.network_interface.source.type_unmapped_code","equals"=99,"any_of"=[["ecspect.network_interface.source.type_label_ref"]]}]},"peripheral"={"fields"={"id"={"cardinality"="scalar"},"name"={"cardinality"="scalar","required"=true},"raw.uid_numeric"={"cardinality"="scalar","raw_type"="long"}},"dependent_any_of"={"raw.uid_numeric"=[["id"]]},"forbidden"=["ecspect.policy","ecspect.classification","ecspect.resource","ecspect.check","ecspect.assessment","ecspect.kb_article","ecspect.patch_timespan","ecspect.ai_model","ecspect.classification_sources","ecspect.network_interface","ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"iam_role"=ecspect_shared_2,"resource"=ecspect_shared_2,"session"=ecspect_shared_2,"sensor"=ecspect_shared_2,"ai_model"=ecspect_shared_2,"ai_agent"=ecspect_shared_2,"databucket"=ecspect_shared_2,"database"=ecspect_shared_2,"data_table"=ecspect_shared_2,"scim_resource"=ecspect_shared_2,"sso_resource"=ecspect_shared_2,"security_control_scan"={"forbidden"=ecspect_shared_5},"application"={"forbidden"=ecspect_shared_5},"script"={"fields"={"id"={"cardinality"="scalar"},"name"={"cardinality"="scalar"},"sub_type"={"cardinality"="scalar","allowed_values"=["windows_command_prompt","powershell","python","javascript","vbscript","unix_shell","vba"]}},"forbidden"=ecspect_shared_5}},"untagged"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.ip"]}},"presence"={"untagged"=true,"max_occurrences"=1}}},"forbidden"=["event.ecspect.group_subgroup","event.ecspect.group_update"]}}} in
let ecspect_shared_1 = {"ecspect.target.entitlement.subject"={"cardinality"="scalar"}} in
# transition selection; class-local source facts and source-owned constraints.
# The four new logical subjects share one fixed case; outcome guards stay distinct.
let c = import "../../../library/composition.ncl" in
let logical_subject = import "logical-subject.ncl" in
let with_logical = fun branch =>
  (std.record.remove "cases" branch) & {cases = c.fields {
    local = branch.cases,
    logical = {"logical_group" = logical_subject},
  }}
in
let local = {
  "variant" = {
    "field" = "event.outcome",
    "required" = false,
    "untagged" = {
      "variant" = ecspect_shared_0,
      "fields" = ecspect_shared_1,
    },
    "cases" = {
      "success" = {
        "variant" = ecspect_shared_0,
        "fields" = {
          "event.ecspect.iam_role_observation" = {
            "cardinality" = "array",
            "fields" = {
              "native" = {
                "cardinality" = "scalar",
                "forbidden" = ["state_mode"],
              },
            },
          },
          "ecspect.target.entitlement.subject" = {
            "cardinality" = "scalar",
          },
        },
      },
      "failure" = {
        "variant" = ecspect_shared_0,
        "fields" = ecspect_shared_1,
      },
      "unknown" = {
        "variant" = ecspect_shared_0,
        "fields" = ecspect_shared_1,
      },
    },
  },
} in
local & {variant = {
  untagged = {variant = with_logical local.variant.untagged.variant},
  cases = {
    success = {variant = with_logical local.variant.cases.success.variant},
    failure = {variant = with_logical local.variant.cases.failure.variant},
    unknown = {variant = with_logical local.variant.cases.unknown.variant},
  },
}}
