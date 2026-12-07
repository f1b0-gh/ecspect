let ecspect_shared_0 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_1 = {"forbidden"=["user_observation_ref","alternate_uid_ref","numeric_uid_ref","full_name_ref","email_ref"]} in
let selection = import "../../../library/catalogue/finding-source-selections.ncl" in
# access-analysis; complete fields and source-owned constraints.
{
  "fields" = {
    "event.ecspect.access_analysis" = {
      "cardinality" = "scalar",
      "fields" = {
        "access_level" = {
          "cardinality" = "scalar",
        },
        "access_type" = {
          "cardinality" = "scalar",
        },
        "condition" = {
          "cardinality" = "array",
          "fields" = {
            "key" = ecspect_shared_0,
            "value" = {
              "cardinality" = "scalar",
            },
            "values" = {
              "cardinality" = "array",
            },
          },
          "any_of" = [
            ["value"],
            ["values"],
          ],
        },
        "accessors" = {
          "cardinality" = "array",
          "required" = selection.iam_accessors_required,
          "fields" = {
            "user_observation_ref" = {"cardinality" = "scalar"},
            "binding" = {
              "cardinality" = "scalar",
            },
            "user_ref" = {
              "cardinality" = "scalar",
            },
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
            "full_name_ref" = {
              "cardinality" = "scalar",
            },
            "email_ref" = {
              "cardinality" = "scalar",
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
                      "organization_ref" = ecspect_shared_0,
                    },
                    "forbidden" = ["cloud_account_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_account" = {
                    "fields" = {
                      "cloud_account_ref" = ecspect_shared_0,
                    },
                    "forbidden" = ["organization_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_project" = {
                    "fields" = {
                      "cloud_project_ref" = ecspect_shared_0,
                    },
                    "forbidden" = ["organization_ref", "cloud_account_ref"],
                  },
                },
              },
            },
            "groups" = {
              "cardinality" = "array",
              "fields" = {
                "group_ref" = ecspect_shared_0,
                "privilege_refs" = {
                  "cardinality" = "array",
                },
              },
            },
            "credential_uid_ref" = {
              "cardinality" = "scalar",
            },
            "programmatic_credential_refs" = {
              "cardinality" = "array",
            },
          },
          "variant" = {
            "field" = "binding",
            "required" = true,
            "cases" = {
              "source_observation" = {
                "fields" = {"user_observation_ref" = {"cardinality" = "scalar", "required" = true}},
                "forbidden" = ["user_ref", "uid_ref", "alternate_uid_ref", "numeric_uid_ref", "name_ref", "full_name_ref", "email_ref", "mfa_device_assigned", "phone_number", "forward_address", "account", "groups", "credential_uid_ref", "programmatic_credential_refs"],
              },
              "user" = ecspect_shared_1,
              "target_user" = ecspect_shared_1,
              "effective_user" = ecspect_shared_1,
              "observed_identifiers" = {
                "forbidden" = ["user_observation_ref", "user_ref"],
              },
            },
          },
          "dependent_values" = [
            {
              "field" = "binding",
              "equals" = "user",
              "any_of" = [
                ["user_ref"],
              ],
            },
            {
              "field" = "binding",
              "equals" = "target_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
            {
              "field" = "binding",
              "equals" = "effective_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
          ],
          "any_of" = [
            ["user_observation_ref"],
            ["uid_ref"],
            ["name_ref"],
            ["account"],
          ],
          "dependent_any_of" = {
            "numeric_uid_ref" = [
              ["uid_ref"],
            ],
          },
        },
      },
    },
  },
}
