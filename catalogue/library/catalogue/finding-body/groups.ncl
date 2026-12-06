let membership = import "group-membership-layout.ncl" in
let ecspect_shared_0 = {"field"="ecspect.identity.layout","required"=false,"untagged"={"fields"={"id"={"cardinality"="scalar"}}},"cases"={"producer"={"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string"]}}},"alternate"={"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string"]},"name"={"required"=true,"cardinality"="scalar"}}},"producer_alternate"={"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string"]}}},"producer_numeric"={"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","long_decimal"]}}},"producer_alternate_numeric"={"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string","long_decimal"]}}}}} in
let ecspect_shared_1 = {"id"={},"name"={"cardinality"="scalar"},"ecspect.identity.layout"={"cardinality"="scalar"},"ecspect.group.privilege_layout"={"cardinality"="scalar","allowed_values"=["empty","reported","native_user","native_target_user","native_effective_user","native_service","native_origin_service","native_target_service"]}} in
let ecspect_shared_2 = ["ecspect.group.privileges","ecspect.group.privilege_layout","ecspect.group.privilege_refs","ecspect.group.primary_subject_ref","ecspect.group.type_ref","ecspect.group.permission_owner_ref"] in
# Groups retain their native roles and exact source metadata body.
let source_group = import "../../process-source/group.ncl" in
{
  "fields" = {
    "group" = {
      "cardinality" = "scalar_or_array",
      "fields" = {
        "id" = {
        },
        "name" = {
          "cardinality" = "scalar",
        },
        "domain" = {
          "cardinality" = "scalar",
        },
        "ecspect.context.role" = {
          "cardinality" = "scalar",
        },
        "ecspect.group" = source_group.metadata_body,
        "ecspect.identity.layout" = {
          "cardinality" = "scalar",
        },
      },
      "dependent_any_of" = {
        "ecspect.group" = [["id"], ["name"]],
      },
      "variant" = {
        "field" = "ecspect.context.role",
        "required" = false,
        "cases" = {
          "api_group" = {
            "any_of" = [["id"], ["name"]],
            "fields" = ecspect_shared_1,
            "variant" = ecspect_shared_0,
            "forbidden" = ["ecspect.group.primary_subject_ref", "ecspect.group.type_ref"],
          },
          "policy_group" = {
            "any_of" = [["id"], ["name"]],
            "fields" = ecspect_shared_1,
            "variant" = ecspect_shared_0,
            "forbidden" = ["ecspect.group.primary_subject_ref", "ecspect.group.type_ref"],
          },
          "resource_group" = {
            "any_of" = [["id"], ["name"]],
            "fields" = ecspect_shared_1,
            "variant" = ecspect_shared_0,
            "forbidden" = ["ecspect.group.primary_subject_ref", "ecspect.group.type_ref"],
          },
          "accessor_membership" = {
            "any_of" = [["id"], ["name"]],
            "fields" = {
              "id" = {
              },
              "name" = {
                "cardinality" = "scalar",
              },
              "ecspect.identity.layout" = {
                "cardinality" = "scalar",
              },
            },
            "variant" = ecspect_shared_0,
            "forbidden" = ecspect_shared_2,
          },
          "process_group" = {
            "any_of" = [["id"], ["name"]],
            "fields" = ecspect_shared_1,
            "variant" = ecspect_shared_0,
            "forbidden" = ["ecspect.group.primary_subject_ref", "ecspect.group.type_ref"],
          },
          "process_user_group" = {
            "any_of" = [["id"], ["name"]],
            "fields" = {
              "id" = {
              },
              "name" = {
                "cardinality" = "scalar",
              },
              "ecspect.identity.layout" = {
                "cardinality" = "scalar",
              },
              "ecspect.group.privilege_layout" = {
                "cardinality" = "scalar",
                "allowed_values" = ["empty"],
              },
            },
            "variant" = ecspect_shared_0,
            "forbidden" = ["ecspect.group.privileges", "ecspect.group.privilege_refs", "ecspect.group.primary_subject_ref", "ecspect.group.type_ref", "ecspect.group.permission_owner_ref"],
          },
          finding_assignee_member_group = membership.group_case assignee_group,
          related_manager_member_group = membership.group_case assignee_group,
          "assignee_group" = {
            "any_of" = [["id"], ["name"]],
            "fields" = ecspect_shared_1,
            "variant" = ecspect_shared_0,
            "forbidden" = ["ecspect.group.primary_subject_ref", "ecspect.group.type_ref"],
          },
          "proxy_pool" = {
            "any_of" = [["id"], ["name"]],
            "fields" = ecspect_shared_1,
            "variant" = ecspect_shared_0,
            "forbidden" = ["ecspect.group.primary_subject_ref", "ecspect.group.type_ref"],
          },
        },
        "untagged" = {
          "fields" = {
            "ecspect.identity.layout" = {
              "cardinality" = "scalar",
            },
          },
          "variant" = ecspect_shared_0,
          "forbidden" = ecspect_shared_2,
        },
      },
    },
  },
  "record_references" = source_group.native_references,
}
