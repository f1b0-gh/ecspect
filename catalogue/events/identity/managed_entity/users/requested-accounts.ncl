let ecspect_shared_0 = {"field"="user","variant"="prospective_profile"} in
let ecspect_shared_1 = {"field"="requested_account","variant"="native_user_account"} in
let ecspect_shared_2 = {"field"="requested_account","variant"="associated_cloud_account"} in
let ecspect_shared_3 = {"field"="requested_account","variant"="associated_cloud_project"} in
let ecspect_shared_4 = {"field"="requested_account","variant"="associated_organization"} in
let ecspect_shared_5 = {"alternatives"=[{"descend"=[{"field"="account.id"}],"root"="cloud.origin","value_type"="string"},{"descend"=[{"field"="account.id"}],"root"="cloud.target","value_type"="string"}],"descend"=[{"field"="account.id"}],"root"="cloud","value_type"="string"} in
let ecspect_shared_6 = {"alternatives"=[{"descend"=[{"field"="project.id"}],"root"="cloud.origin","value_type"="string"},{"descend"=[{"field"="project.id"}],"root"="cloud.target","value_type"="string"}],"descend"=[{"field"="project.id"}],"root"="cloud","value_type"="string"} in
let ecspect_shared_7 = {"alternatives"=[{"descend"=[{"field"="id"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="id"}],"root"="user.effective","value_type"="string"}],"root"="user.id","value_type"="string"} in
let ecspect_shared_8 = [{"field"="account.id"}] in
let ecspect_shared_9 = [{"field"="project.id"}] in
let ecspect_shared_10 = {"fields"={"current_native_ref"={"cardinality"="scalar","required"=true}},"forbidden"=["current_identity_layout_ref"]} in
let ecspect_shared_11 = [{"field"="id"}] in
let ecspect_shared_12 = [{"field"="ecspect.account.on_premises_sync_enabled"}] in
let ecspect_shared_13 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=2,"target_field"="id"} in
let ecspect_shared_14 = [{"field"="ecspect.account.type_label"}] in
let ecspect_shared_15 = [{"field"="ecspect.account.disabled"}] in
let ecspect_shared_16 = [{"field"="ecspect.account.labels"}] in
let ecspect_shared_17 = [{"field"="ecspect.account.locked"}] in
let ecspect_shared_18 = [{"field"="ecspect.account.kind"}] in
let ecspect_shared_19 = [{"field"="ecspect.account.tags"}] in
let ecspect_shared_20 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=2,"target_field"="ecspect.account.on_premises_sync_enabled"} in
let ecspect_shared_21 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=2,"target_field"="ecspect.account.type_label"} in
let ecspect_shared_22 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=2,"target_field"="ecspect.account.disabled"} in
let ecspect_shared_23 = [{"field"="account.name"}] in
let ecspect_shared_24 = [{"field"="project.name"}] in
let ecspect_shared_25 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=2,"target_field"="ecspect.account.labels"} in
let ecspect_shared_26 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=2,"target_field"="ecspect.account.locked"} in
let ecspect_shared_27 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=2,"target_field"="ecspect.account.kind"} in
let ecspect_shared_28 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=2,"target_field"="ecspect.account.tags"} in
let ecspect_shared_29 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_30 = [{"field"="name"}] in
let ecspect_shared_31 = {"root"="cloud","alternatives"=[{"root"="cloud.origin"},{"root"="cloud.target"}]} in
let ecspect_shared_32 = [{"field"="entity.display_name"}] in
let ecspect_shared_33 = [{"field"="ecspect.project_account.on_premises_sync_enabled"}] in
let ecspect_shared_34 = [{"field"="ecspect.project_account.type_label"}] in
let ecspect_shared_35 = [{"field"="ecspect.project_account.disabled"}] in
let ecspect_shared_36 = [{"field"="ecspect.project_account.labels"}] in
let ecspect_shared_37 = [{"field"="ecspect.project_account.locked"}] in
let ecspect_shared_38 = [{"field"="ecspect.project_account.kind"}] in
let ecspect_shared_39 = [{"field"="ecspect.project_account.tags"}] in
let ecspect_shared_40 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=2,"target_field"="account.id"} in
let ecspect_shared_41 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=2,"target_field"="project.id"} in
let ecspect_shared_42 = {"field"="current_on_premises_sync_enabled_ref"} in
let ecspect_shared_43 = [{"field"="ecspect.account.identity_layout"}] in
let ecspect_shared_44 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_45 = {"root"="user.entity.display_name","value_type"="string"} in
let ecspect_shared_46 = [["current_uid_ref"],["desired_uid"]] in
let role_cases = import "../../../../library/owned-account-identity-selection.ncl" in
let c = import "../../../../library/composition.ncl" in
# Requested account slots; an actual anchor never supplies an omitted source field.
{
  "fields" = {
    "requested_account" = {
      "cardinality" = "scalar",
      "fields" = {
        "current_binding" = {
          "cardinality" = "scalar",
        },
        "current_native_ref" = {
          "cardinality" = "scalar",
        },
        "current_identity_layout_ref" = {
          "cardinality" = "scalar",
        },
        "current_disabled_ref" = {
          "cardinality" = "scalar",
        },
        "desired_disabled" = {
          "cardinality" = "scalar",
        },
        "current_locked_ref" = {
          "cardinality" = "scalar",
        },
        "desired_locked" = {
          "cardinality" = "scalar",
        },
        "current_on_premises_sync_enabled_ref" = {
          "cardinality" = "scalar",
        },
        "desired_on_premises_sync_enabled" = {
          "cardinality" = "scalar",
        },
        "current_label_refs" = {
          "cardinality" = "array",
        },
        "desired_labels" = {
          "cardinality" = "array",
        },
        "current_name_ref" = {
          "cardinality" = "scalar",
        },
        "desired_name" = ecspect_shared_44,
        "current_tag_refs" = {
          "cardinality" = "array",
        },
        "desired_tags" = {
          "cardinality" = "array",
          "fields" = {
            "key" = {
              "cardinality" = "scalar",
              "required" = true,
              "min_length" = 0,
            },
            "value" = ecspect_shared_44,
            "values" = {
              "cardinality" = "array",
            },
          },
          "any_of" = [
            ["value"],
            ["values"],
          ],
        },
        "current_type_label_ref" = {
          "cardinality" = "scalar",
        },
        "desired_type_label" = {
          "cardinality" = "scalar",
        },
        "current_kind_ref" = {
          "cardinality" = "scalar",
        },
        "desired_kind" = {
          "cardinality" = "scalar",
          "allowed_values" = ["unknown", "ldap_account", "windows_account", "aws_iam_user", "aws_iam_role", "gcp_account", "entra_id_account", "macos_account", "apple_account", "linux_account", "aws_account", "gcp_project", "oci_compartment", "azure_subscription", "salesforce_account", "google_workspace", "servicenow_instance", "m365_tenant", "email_account", "active_directory_account", "other"],
        },
        "current_uid_ref" = {
          "cardinality" = "scalar",
        },
        "desired_uid" = ecspect_shared_44,
        "current_numeric_uid_ref" = {
          "cardinality" = "scalar",
        },
        "desired_numeric_uid" = {
          "cardinality" = "scalar",
        },
      },
      "any_of" = [
        ["current_uid_ref"],
        ["current_name_ref"],
        ["desired_uid"],
        ["desired_name"],
      ],
      "not_together" = [
        ["current_disabled_ref", "desired_disabled"],
        ["current_locked_ref", "desired_locked"],
        ["current_on_premises_sync_enabled_ref", "desired_on_premises_sync_enabled"],
        ["current_label_refs", "desired_labels"],
        ["current_name_ref", "desired_name"],
        ["current_tag_refs", "desired_tags"],
        ["current_type_label_ref", "desired_type_label"],
        ["current_kind_ref", "desired_kind"],
        ["current_uid_ref", "desired_uid"],
        ["current_numeric_uid_ref", "desired_numeric_uid"],
      ],
      "dependent_any_of" = {
        "current_numeric_uid_ref" = ecspect_shared_46,
        "desired_numeric_uid" = ecspect_shared_46,
      },
      "variant" = {
        "field" = "current_binding",
        "required" = false,
        "untagged" = {
          "forbidden" = ["current_native_ref", "current_identity_layout_ref", "current_disabled_ref", "current_locked_ref", "current_on_premises_sync_enabled_ref", "current_label_refs", "current_name_ref", "current_tag_refs", "current_type_label_ref", "current_kind_ref", "current_uid_ref", "current_numeric_uid_ref"],
        },
        "cases" = {
          "native_user_account" = {
            "fields" = {
              "current_native_ref" = ecspect_shared_29,
              "current_identity_layout_ref" = ecspect_shared_29,
            },
          },
          "associated_organization" = ecspect_shared_10,
          "associated_cloud_account" = ecspect_shared_10,
          "associated_cloud_project" = ecspect_shared_10,
        },
      },
    },
  },
}
& {
  "record_references" = c.fields { original = {
    "prospective_account_owner_native_user_account" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_native_ref",
          },
        ],
      },
      "target" = {
        "root" = "user",
        "alternatives" = [
          {
            "root" = "user.target",
          },
          {
            "root" = "user.effective",
          },
        ],
      },
    },
    "prospective_account_native_user_account_current_disabled_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_disabled_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.ecspect.account.disabled",
        "value_type" = "boolean",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_15,
            "value_type" = "boolean",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_15,
            "value_type" = "boolean",
          },
        ],
      },
      "within" = ecspect_shared_22,
    },
    "prospective_account_native_user_account_current_locked_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_locked_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.ecspect.account.locked",
        "value_type" = "boolean",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_17,
            "value_type" = "boolean",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_17,
            "value_type" = "boolean",
          },
        ],
      },
      "within" = ecspect_shared_26,
    },
    "prospective_account_native_user_account_current_on_premises_sync_enabled_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          ecspect_shared_42,
        ],
      },
      "target" = {
        "root" = "user.ecspect.account.on_premises_sync_enabled",
        "value_type" = "boolean",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_12,
            "value_type" = "boolean",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_12,
            "value_type" = "boolean",
          },
        ],
      },
      "within" = ecspect_shared_20,
    },
    "prospective_account_native_user_account_current_label_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_label_refs",
          },
        ],
      },
      "target" = {
        "root" = "user.ecspect.account.labels",
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_16,
            "value_type" = "string",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_16,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_25,
    },
    "prospective_account_native_user_account_current_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.name",
        "value_type" = "string",
        "alternatives" = [
          ecspect_shared_45,
          {
            "root" = "user.target",
            "descend" = ecspect_shared_30,
            "value_type" = "string",
          },
          {
            "root" = "user.target",
            "descend" = ecspect_shared_32,
            "value_type" = "string",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_30,
            "value_type" = "string",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_32,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_fields" = ["name", "entity.display_name"],
      },
    },
    "prospective_account_native_user_account_current_tag_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_tag_refs",
          },
        ],
      },
      "target" = {
        "root" = "user.ecspect.account.tags",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_19,
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_19,
          },
        ],
      },
      "within" = ecspect_shared_28,
    },
    "prospective_account_native_user_account_current_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_type_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.ecspect.account.type_label",
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_14,
            "value_type" = "string",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_14,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_21,
    },
    "prospective_account_native_user_account_current_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_kind_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.ecspect.account.kind",
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_18,
            "value_type" = "string",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_18,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_27,
    },
    "prospective_account_native_user_account_current_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.id",
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_11,
            "value_type" = "string",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_11,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_13,
    },
    "prospective_account_native_user_account_current_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_numeric_uid_ref",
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
            "descend" = ecspect_shared_11,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_11,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
        ],
      },
      "within" = ecspect_shared_13,
    },
    "prospective_account_owner_associated_organization" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_native_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
      },
      "requires" = ["ecspect.account.identity_layout"],
    },
    "prospective_account_associated_organization_current_disabled_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_disabled_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
        "descend" = ecspect_shared_15,
        "value_type" = "boolean",
      },
      "within" = ecspect_shared_22,
    },
    "prospective_account_associated_organization_current_locked_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_locked_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
        "descend" = ecspect_shared_17,
        "value_type" = "boolean",
      },
      "within" = ecspect_shared_26,
    },
    "prospective_account_associated_organization_current_on_premises_sync_enabled_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          ecspect_shared_42,
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
        "descend" = ecspect_shared_12,
        "value_type" = "boolean",
      },
      "within" = ecspect_shared_20,
    },
    "prospective_account_associated_organization_current_label_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_label_refs",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
        "descend" = ecspect_shared_16,
        "value_type" = "string",
      },
      "within" = ecspect_shared_25,
    },
    "prospective_account_associated_organization_current_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
        "descend" = ecspect_shared_30,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_field" = "name",
      },
    },
    "prospective_account_associated_organization_current_tag_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_tag_refs",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
        "descend" = ecspect_shared_19,
      },
      "within" = ecspect_shared_28,
    },
    "prospective_account_associated_organization_current_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_type_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
        "descend" = ecspect_shared_14,
        "value_type" = "string",
      },
      "within" = ecspect_shared_21,
    },
    "prospective_account_associated_organization_current_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_kind_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
        "descend" = ecspect_shared_18,
        "value_type" = "string",
      },
      "within" = ecspect_shared_27,
    },
    "prospective_account_associated_organization_current_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
        "descend" = ecspect_shared_11,
        "value_type" = "string",
      },
      "within" = ecspect_shared_13,
    },
    "prospective_account_associated_organization_current_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
        "descend" = ecspect_shared_11,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_13,
    },
    "prospective_account_owner_associated_cloud_account" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_native_ref",
          },
        ],
      },
      "target" = ecspect_shared_31,
      "requires" = ["ecspect.account.identity_layout"],
    },
    "prospective_account_associated_cloud_account_current_disabled_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_disabled_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_15,
        "value_type" = "boolean",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_15,
            "value_type" = "boolean",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_15,
            "value_type" = "boolean",
          },
        ],
      },
      "within" = ecspect_shared_22,
    },
    "prospective_account_associated_cloud_account_current_locked_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_locked_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_17,
        "value_type" = "boolean",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_17,
            "value_type" = "boolean",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_17,
            "value_type" = "boolean",
          },
        ],
      },
      "within" = ecspect_shared_26,
    },
    "prospective_account_associated_cloud_account_current_on_premises_sync_enabled_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          ecspect_shared_42,
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_12,
        "value_type" = "boolean",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_12,
            "value_type" = "boolean",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_12,
            "value_type" = "boolean",
          },
        ],
      },
      "within" = ecspect_shared_20,
    },
    "prospective_account_associated_cloud_account_current_label_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_label_refs",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_16,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_16,
            "value_type" = "string",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_16,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_25,
    },
    "prospective_account_associated_cloud_account_current_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_23,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_23,
            "value_type" = "string",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_23,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_field" = "account.name",
      },
    },
    "prospective_account_associated_cloud_account_current_tag_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_tag_refs",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_19,
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_19,
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_19,
          },
        ],
      },
      "within" = ecspect_shared_28,
    },
    "prospective_account_associated_cloud_account_current_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_type_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_14,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_14,
            "value_type" = "string",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_14,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_21,
    },
    "prospective_account_associated_cloud_account_current_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_kind_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_18,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_18,
            "value_type" = "string",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_18,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_27,
    },
    "prospective_account_associated_cloud_account_current_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_8,
            "value_type" = "string",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_8,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_40,
    },
    "prospective_account_associated_cloud_account_current_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_8,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_8,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
        ],
      },
      "within" = ecspect_shared_40,
    },
    "prospective_account_owner_associated_cloud_project" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_native_ref",
          },
        ],
      },
      "target" = ecspect_shared_31,
      "requires" = ["ecspect.project_account.identity_layout"],
    },
    "prospective_account_associated_cloud_project_current_disabled_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_disabled_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_35,
        "value_type" = "boolean",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_35,
            "value_type" = "boolean",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_35,
            "value_type" = "boolean",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_field" = "ecspect.project_account.disabled",
      },
    },
    "prospective_account_associated_cloud_project_current_locked_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_locked_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_37,
        "value_type" = "boolean",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_37,
            "value_type" = "boolean",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_37,
            "value_type" = "boolean",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_field" = "ecspect.project_account.locked",
      },
    },
    "prospective_account_associated_cloud_project_current_on_premises_sync_enabled_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          ecspect_shared_42,
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_33,
        "value_type" = "boolean",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_33,
            "value_type" = "boolean",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_33,
            "value_type" = "boolean",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_field" = "ecspect.project_account.on_premises_sync_enabled",
      },
    },
    "prospective_account_associated_cloud_project_current_label_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_label_refs",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_36,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_36,
            "value_type" = "string",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_36,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_field" = "ecspect.project_account.labels",
      },
    },
    "prospective_account_associated_cloud_project_current_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_24,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_24,
            "value_type" = "string",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_24,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_field" = "project.name",
      },
    },
    "prospective_account_associated_cloud_project_current_tag_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_tag_refs",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_39,
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_39,
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_39,
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_field" = "ecspect.project_account.tags",
      },
    },
    "prospective_account_associated_cloud_project_current_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_type_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_34,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_34,
            "value_type" = "string",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_34,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_field" = "ecspect.project_account.type_label",
      },
    },
    "prospective_account_associated_cloud_project_current_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_kind_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_38,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_38,
            "value_type" = "string",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_38,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_field" = "ecspect.project_account.kind",
      },
    },
    "prospective_account_associated_cloud_project_current_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_9,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_9,
            "value_type" = "string",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_9,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_41,
    },
    "prospective_account_associated_cloud_project_current_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_9,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_9,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_9,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
        ],
      },
      "within" = ecspect_shared_41,
    },
    "prospective_account_identity_layout" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_identity_layout_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.ecspect.account.identity_layout",
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_43,
            "value_type" = "string",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_43,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 2,
        "target_field" = "ecspect.account.identity_layout",
      },
    },
  },  selections = {
    "prospective_account_associated_cloud_account_current_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "alternatives" = [
          {
            "descend" = ecspect_shared_23,
            "root" = "cloud.origin",
            "value_type" = "string",
          },
          {
            "descend" = ecspect_shared_23,
            "root" = "cloud.target",
            "value_type" = "string",
          },
        ],
        "descend" = ecspect_shared_23,
        "root" = "cloud",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.cloud_account_name,
      },
    },
    "prospective_account_associated_cloud_account_current_numeric_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_5,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.cloud_account_numeric_uid,
      },
    },
    "prospective_account_associated_cloud_account_current_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_2,
          {
            "field" = "current_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_5,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.cloud_account_uid,
      },
    },
    "prospective_account_associated_cloud_project_current_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "alternatives" = [
          {
            "descend" = ecspect_shared_24,
            "root" = "cloud.origin",
            "value_type" = "string",
          },
          {
            "descend" = ecspect_shared_24,
            "root" = "cloud.target",
            "value_type" = "string",
          },
        ],
        "descend" = ecspect_shared_24,
        "root" = "cloud",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.cloud_project_account_name,
      },
    },
    "prospective_account_associated_cloud_project_current_numeric_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_6,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.cloud_project_account_numeric_uid,
      },
    },
    "prospective_account_associated_cloud_project_current_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_3,
          {
            "field" = "current_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_6,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.cloud_project_account_uid,
      },
    },
    "prospective_account_associated_organization_current_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_30,
        "root" = "organization",
        "value_type" = "string",
        "variant" = "associated_account",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.organization_account_name,
      },
    },
    "prospective_account_associated_organization_current_numeric_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_11,
        "root" = "organization",
        "value_type" = "string",
        "variant" = "associated_account",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.organization_account_numeric_uid,
      },
    },
    "prospective_account_associated_organization_current_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_4,
          {
            "field" = "current_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_11,
        "root" = "organization",
        "value_type" = "string",
        "variant" = "associated_account",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.organization_account_uid,
      },
    },
    "prospective_account_native_user_account_current_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "alternatives" = [
          ecspect_shared_45,
          {
            "descend" = ecspect_shared_30,
            "root" = "user.target",
            "value_type" = "string",
          },
          {
            "descend" = ecspect_shared_32,
            "root" = "user.target",
            "value_type" = "string",
          },
          {
            "descend" = ecspect_shared_30,
            "root" = "user.effective",
            "value_type" = "string",
          },
          {
            "descend" = ecspect_shared_32,
            "root" = "user.effective",
            "value_type" = "string",
          },
        ],
        "root" = "user.name",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.native_user_account_name,
      },
    },
    "prospective_account_native_user_account_current_numeric_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_7,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.native_user_account_numeric_uid,
      },
    },
    "prospective_account_native_user_account_current_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "current_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_7,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 2,
        "cases" = role_cases.native_user_account_uid,
      },
    },
  }, },
}
