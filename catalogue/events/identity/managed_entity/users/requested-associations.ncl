let ecspect_shared_0 = {"field"="user","variant"="prospective_profile"} in
let ecspect_shared_1 = {"field"="requested_groups","variant"="intended_membership"} in
let ecspect_shared_2 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_3 = {"descend"=[{"field"="id"}],"root"="group","value_type"="string","variant"="requested_user_group"} in
let ecspect_shared_4 = [{"field"="id"}] in
let ecspect_shared_5 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=3,"target_field"="id"} in
let ecspect_shared_6 = {"field"="current","variant"={"cases"=["native_user","observed_identifiers","endpoint_user","target_snapshot","manager_user"]}} in
let ecspect_shared_7 = {"kind"="target_ancestor_reference","field"="ecspect.group.intended_user_ref","depth"=1} in
let ecspect_shared_8 = {"field"="requested_programmatic_credentials"} in
let ecspect_shared_9 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=3,"target_field"="lifecycle.last_activity"} in
let ecspect_shared_10 = {"kind"="source_ancestor_reference","field"="current_organization_ref","depth"=2,"target_field"="id"} in
let ecspect_shared_11 = [["current_uid_ref"],["desired_uid"]] in
let ecspect_shared_12 = {"root"="group","variant"="requested_user_group"} in
let ecspect_shared_13 = [{"field"="name"}] in
let ecspect_shared_14 = [{"field"="lifecycle.last_activity"}] in
let ecspect_shared_15 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_16 = {"root"="entity.target","variant"="credential"} in
let ecspect_shared_17 = {"field"="current_alternate_uid_ref"} in
let role_cases = import "../../../../library/owned-group-organization-selection.ncl" in
let c = import "../../../../library/composition.ncl" in
{
  "fields" = {
    "requested_organization" = {
      "cardinality" = "scalar",
      "fields" = {
        "current_organization_ref" = {
          "cardinality" = "scalar",
        },
        "current_ou_ref" = {
          "cardinality" = "scalar",
        },
        "current_name_ref" = {
          "cardinality" = "scalar",
        },
        "desired_name" = ecspect_shared_2,
        "current_uid_ref" = {
          "cardinality" = "scalar",
        },
        "desired_uid" = ecspect_shared_2,
        "current_numeric_uid_ref" = {
          "cardinality" = "scalar",
        },
        "desired_numeric_uid" = {
          "cardinality" = "scalar",
        },
        "current_ou_name_ref" = {
          "cardinality" = "scalar",
        },
        "desired_ou_name" = ecspect_shared_2,
        "current_ou_uid_ref" = {
          "cardinality" = "scalar",
        },
        "desired_ou_uid" = ecspect_shared_2,
      },
      "any_of" = [
        ["current_name_ref"],
        ["current_uid_ref"],
        ["desired_name"],
        ["desired_uid"],
      ],
      "not_together" = [
        ["current_name_ref", "desired_name"],
        ["current_uid_ref", "desired_uid"],
        ["current_numeric_uid_ref", "desired_numeric_uid"],
        ["current_ou_name_ref", "desired_ou_name"],
        ["current_ou_uid_ref", "desired_ou_uid"],
      ],
      "dependent_any_of" = {
        "current_numeric_uid_ref" = [
          ["current_organization_ref", "current_uid_ref"],
          ["current_organization_ref", "desired_uid"],
        ],
        "desired_numeric_uid" = ecspect_shared_11,
        "current_name_ref" = [
          ["current_organization_ref"],
        ],
        "current_uid_ref" = [
          ["current_organization_ref"],
        ],
        "current_ou_name_ref" = [
          ["current_ou_ref"],
        ],
        "current_ou_uid_ref" = [
          ["current_ou_ref"],
        ],
      },
    },
    "requested_groups" = {
      "cardinality" = "array",
      "fields" = {
        "state" = ecspect_shared_15,
        "current_group_observation_ref" = {
          "cardinality" = "scalar",
        },
        "existing_group_ref" = {
          "cardinality" = "scalar",
        },
        "requested_group" = {
          "cardinality" = "scalar",
          "fields" = {
            "current_native_ref" = {
              "cardinality" = "scalar",
            },
            "current_description_ref" = {
              "cardinality" = "scalar",
            },
            "desired_description" = ecspect_shared_2,
            "current_domain_ref" = {
              "cardinality" = "scalar",
            },
            "desired_domain" = ecspect_shared_2,
            "current_name_ref" = {
              "cardinality" = "scalar",
            },
            "desired_name" = ecspect_shared_2,
            "current_privileges_ref" = {
              "cardinality" = "scalar",
            },
            "desired_privileges" = {
              "cardinality" = "array",
            },
            "current_type_ref" = {
              "cardinality" = "scalar",
            },
            "desired_type" = ecspect_shared_2,
            "current_uid_ref" = {
              "cardinality" = "scalar",
            },
            "desired_uid" = ecspect_shared_2,
            "current_alternate_uid_ref" = {
              "cardinality" = "scalar",
            },
            "desired_alternate_uid" = ecspect_shared_2,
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
            ["current_description_ref", "desired_description"],
            ["current_domain_ref", "desired_domain"],
            ["current_name_ref", "desired_name"],
            ["current_privileges_ref", "desired_privileges"],
            ["current_type_ref", "desired_type"],
            ["current_uid_ref", "desired_uid"],
            ["current_alternate_uid_ref", "desired_alternate_uid"],
            ["current_numeric_uid_ref", "desired_numeric_uid"],
          ],
          "dependent_any_of" = {
            "current_description_ref" = [
              ["current_native_ref"],
            ],
            "current_domain_ref" = [
              ["current_native_ref"],
            ],
            "current_name_ref" = [
              ["current_native_ref"],
            ],
            "current_privileges_ref" = [
              ["current_native_ref"],
            ],
            "current_type_ref" = [
              ["current_native_ref"],
            ],
            "current_uid_ref" = [
              ["current_native_ref"],
            ],
            "current_alternate_uid_ref" = [
              ["current_native_ref"],
            ],
            "current_numeric_uid_ref" = [
              ["current_native_ref", "current_uid_ref"],
              ["current_native_ref", "desired_uid"],
            ],
            "desired_numeric_uid" = ecspect_shared_11,
          },
        },
      },
      "variant" = {
        "field" = "state",
        "required" = true,
        "cases" = {
          "actual_membership" = {
            "fields" = {
              "current_group_observation_ref" = ecspect_shared_15,
            },
            "forbidden" = ["existing_group_ref", "requested_group"],
          },
          "intended_membership" = {
            "forbidden" = ["current_group_observation_ref"],
          },
        },
      },
      "one_of" = [
        ["current_group_observation_ref"],
        ["existing_group_ref"],
        ["requested_group"],
      ],
    },
    "requested_programmatic_credentials" = {
      "cardinality" = "array",
      "fields" = {
        "actual_credential_ref" = {
          "cardinality" = "scalar",
        },
        "requested_credential" = {
          "cardinality" = "scalar",
          "fields" = {
            "current_native_ref" = {
              "cardinality" = "scalar",
            },
            "current_uid_ref" = {
              "cardinality" = "scalar",
            },
            "current_type_ref" = {
              "cardinality" = "scalar",
            },
            "current_last_used_time_ref" = {
              "cardinality" = "scalar",
            },
            "current_last_used_time_dt_ref" = {
              "cardinality" = "scalar",
            },
            "desired_uid" = ecspect_shared_2,
            "desired_type" = ecspect_shared_2,
          },
          "any_of" = ecspect_shared_11,
          "not_together" = [
            ["current_uid_ref", "desired_uid"],
            ["current_type_ref", "desired_type"],
          ],
          "dependent_any_of" = {
            "current_uid_ref" = [
              ["current_native_ref"],
            ],
            "current_type_ref" = [
              ["current_native_ref"],
            ],
            "current_last_used_time_ref" = [
              ["current_native_ref"],
            ],
            "current_last_used_time_dt_ref" = [
              ["current_native_ref"],
            ],
          },
          "forbidden" = ["last_used_time", "last_used_time_dt", "desired_last_used_time", "desired_last_used_time_dt"],
        },
        "state" = {
          "cardinality" = "scalar",
          "required" = true,
          "allowed_values" = ["actual", "intended"],
        },
      },
      "one_of" = [
        ["actual_credential_ref"],
        ["requested_credential"],
      ],
      "variant" = {
        "field" = "state",
        "required" = true,
        "cases" = {
          "actual" = {
            "forbidden" = ["requested_credential.desired_uid", "requested_credential.desired_type"],
          },
          "intended" = {
            "fields" = {
              "requested_credential.desired_uid" = {
                "cardinality" = "scalar",
              },
              "requested_credential.desired_type" = {
                "cardinality" = "scalar",
              },
            },
            "any_of" = [
              ["requested_credential.desired_uid"],
              ["requested_credential.desired_type"],
            ],
            "forbidden" = ["actual_credential_ref"],
          },
        },
      },
    },
  },
}
& {
  "record_references" = c.fields { original = {
    "prospective_current_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "current",
          },
          {
            "field" = "group_refs",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "groups",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor",
        "depth" = 2,
      },
    },
    "prospective_mixed_actual_membership" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "requested_groups",
            "variant" = "actual_membership",
          },
          {
            "field" = "current_group_observation_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "groups",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor",
        "depth" = 1,
      },
    },
    "prospective_desired_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "desired_group_refs",
          },
        ],
      },
      "target" = ecspect_shared_12,
      "within" = ecspect_shared_7,
    },
    "prospective_existing_group_membership" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "existing_group_ref",
          },
        ],
      },
      "target" = ecspect_shared_12,
      "within" = ecspect_shared_7,
    },
    "prospective_requested_group_current_owner" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          {
            "field" = "current_native_ref",
          },
        ],
      },
      "target" = ecspect_shared_12,
      "within" = ecspect_shared_7,
    },
    "prospective_credential" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "actual_credential_ref",
          },
        ],
      },
      "target" = ecspect_shared_16,
    },
    "prospective_credential_current_owner" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "requested_credential",
          },
          {
            "field" = "current_native_ref",
          },
        ],
      },
      "target" = ecspect_shared_16,
    },
    "prospective_organization_current_organization_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "requested_organization",
          },
          {
            "field" = "current_organization_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_organization",
      },
    },
    "prospective_organization_current_ou_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "requested_organization",
          },
          {
            "field" = "current_ou_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "organizational_unit",
      },
    },
    "prospective_org_current_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "requested_organization",
          },
          {
            "field" = "current_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "descend" = ecspect_shared_13,
        "variant" = "associated_organization",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_organization_ref",
        "depth" = 2,
        "target_field" = "name",
      },
    },
    "prospective_org_current_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "requested_organization",
          },
          {
            "field" = "current_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "descend" = ecspect_shared_4,
        "variant" = "associated_organization",
        "value_type" = "string",
      },
      "within" = ecspect_shared_10,
    },
    "prospective_org_current_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "requested_organization",
          },
          {
            "field" = "current_numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "descend" = ecspect_shared_4,
        "variant" = "associated_organization",
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_10,
    },
    "prospective_org_current_ou_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "requested_organization",
          },
          {
            "field" = "current_ou_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "descend" = ecspect_shared_13,
        "variant" = "organizational_unit",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_ou_ref",
        "depth" = 2,
        "target_field" = "name",
      },
    },
    "prospective_org_current_ou_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "requested_organization",
          },
          {
            "field" = "current_ou_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "descend" = ecspect_shared_4,
        "variant" = "organizational_unit",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_ou_ref",
        "depth" = 2,
        "target_field" = "id",
      },
    },
    "prospective_group_current_description_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          {
            "field" = "current_description_ref",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "descend" = [
          {
            "field" = "ecspect.group",
          },
          {
            "field" = "description",
          },
        ],
        "variant" = "requested_user_group",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 3,
        "target_field" = "ecspect.group.description",
      },
    },
    "prospective_group_current_domain_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          {
            "field" = "current_domain_ref",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "descend" = [
          {
            "field" = "domain",
          },
        ],
        "variant" = "requested_user_group",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 3,
        "target_field" = "domain",
      },
    },
    "prospective_group_current_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          {
            "field" = "current_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "descend" = ecspect_shared_13,
        "variant" = "requested_user_group",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 3,
        "target_field" = "name",
      },
    },
    "prospective_group_current_privileges_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          {
            "field" = "current_privileges_ref",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "descend" = [
          {
            "field" = "ecspect.group",
          },
          {
            "field" = "privilege_layout",
          },
        ],
        "variant" = "requested_user_group",
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["empty", "native_user", "native_target_user", "native_effective_user", "native_service", "native_origin_service", "native_target_service"],
        },
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 3,
        "target_field" = "ecspect.group.privilege_layout",
      },
    },
    "prospective_group_current_type_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          {
            "field" = "current_type_ref",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "descend" = [
          {
            "field" = "ecspect.group",
          },
          {
            "field" = "type",
          },
        ],
        "variant" = "requested_user_group",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 3,
        "target_field" = "ecspect.group.type",
      },
    },
    "prospective_group_current_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          {
            "field" = "current_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "descend" = ecspect_shared_4,
        "variant" = "requested_user_group",
        "value_type" = "string",
      },
      "within" = ecspect_shared_5,
    },
    "prospective_group_current_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          ecspect_shared_17,
        ],
      },
      "target" = {
        "root" = "group",
        "descend" = ecspect_shared_4,
        "variant" = "requested_user_group",
        "value_type" = "string",
      },
      "within" = ecspect_shared_5,
    },
    "prospective_group_current_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          {
            "field" = "current_numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "descend" = ecspect_shared_4,
        "variant" = "requested_user_group",
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_5,
    },
    "prospective_credential_current_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "requested_credential",
          },
          {
            "field" = "current_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "descend" = ecspect_shared_4,
        "variant" = "credential",
        "value_type" = "string",
      },
      "within" = ecspect_shared_5,
    },
    "prospective_credential_current_type_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "requested_credential",
          },
          {
            "field" = "current_type_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "descend" = [
          {
            "field" = "sub_type",
          },
        ],
        "variant" = "credential",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 3,
        "target_field" = "sub_type",
      },
    },
    "prospective_credential_current_last_used_time_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "requested_credential",
          },
          {
            "field" = "current_last_used_time_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "descend" = ecspect_shared_14,
        "variant" = "credential",
        "value_type" = "number",
      },
      "within" = ecspect_shared_9,
    },
    "prospective_credential_current_last_used_time_dt_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "requested_credential",
          },
          {
            "field" = "current_last_used_time_dt_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "descend" = ecspect_shared_14,
        "variant" = "credential",
        "value_type" = "date_text",
      },
      "within" = ecspect_shared_9,
    },
  },  selections = {
    "prospective_group_current_alternate_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          ecspect_shared_17,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_3,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 3,
        "cases" = role_cases.group_alternate_uid,
      },
    },
    "prospective_group_current_numeric_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          {
            "field" = "current_numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_3,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 3,
        "cases" = role_cases.group_numeric_uid,
      },
    },
    "prospective_group_current_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_1,
          {
            "field" = "requested_group",
          },
          {
            "field" = "current_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_3,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_native_ref",
        "depth" = 3,
        "cases" = role_cases.group_uid,
      },
    },
    "prospective_org_current_numeric_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "requested_organization",
          },
          {
            "field" = "current_numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_4,
        "root" = "organization",
        "value_type" = "string",
        "variant" = "associated_organization",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_organization_ref",
        "depth" = 2,
        "cases" = role_cases.organization_numeric_uid,
      },
    },
    "prospective_org_current_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "requested_organization",
          },
          {
            "field" = "current_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_4,
        "root" = "organization",
        "value_type" = "string",
        "variant" = "associated_organization",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "current_organization_ref",
        "depth" = 2,
        "cases" = role_cases.organization_uid,
      },
    },
  }, },
}
