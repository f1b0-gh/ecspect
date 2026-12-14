let ecspect_shared_0 = {"field"="policies","variant"="classification_policy"} in
let ecspect_shared_1 = {"field"="policies","variant"="generating_policy"} in
let ecspect_shared_2 = {"kind"="source_ancestor_reference","depth"=3,"field"="native_ref","target_field"="id"} in
let ecspect_shared_3 = {"fields"={"native_ref"={"cardinality"="scalar","required"=true}}} in
let ecspect_shared_4 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_5 = {"kind"="source_ancestor_reference","depth"=3,"field"="native_ref","target_field"="name"} in
# Requested agent policies; complete source slots and their local native rules.
let agent_policy_groups_component = import "agent-policy-groups.ncl" in
{
  "body" = {
    "cardinality" = "array",
    "fields" = {
      "native_binding" = {
        "cardinality" = "scalar",
        "allowed_values" = ["generating_policy", "classification_policy"],
      },
      "native_ref" = {
        "cardinality" = "scalar",
      },
      "uid_ref" = {
        "cardinality" = "scalar",
      },
      "name_ref" = {
        "cardinality" = "scalar",
      },
      "type_ref" = {
        "cardinality" = "scalar",
      },
      "description_ref" = {
        "cardinality" = "scalar",
      },
      "version_ref" = {
        "cardinality" = "scalar",
      },
      "numeric_uid_ref" = {
        "cardinality" = "scalar",
      },
      "desired_identifier" = ecspect_shared_4,
      "desired_name" = ecspect_shared_4,
      "desired_type" = ecspect_shared_4,
      "desired_description" = ecspect_shared_4,
      "desired_version" = ecspect_shared_4,
      "data_json" = ecspect_shared_4,
      "desired_numeric_identifier" = {
        "cardinality" = "scalar",
        "minimum" = -9223372036854775808,
        "maximum" = 9223372036854775807,
      },
      "is_applied" = {
        "cardinality" = "scalar",
      },
      "group" = agent_policy_groups_component.body,
    },
    "any_of" = [["uid_ref"], ["name_ref"], ["type_ref"], ["desired_identifier"], ["desired_name"], ["desired_type"]],
    "not_together" = [["uid_ref", "desired_identifier"], ["name_ref", "desired_name"], ["type_ref", "desired_type"], ["description_ref", "desired_description"], ["version_ref", "desired_version"], ["numeric_uid_ref", "desired_numeric_identifier"]],
    "dependent_any_of" = {
      "numeric_uid_ref" = [["native_binding", "native_ref", "uid_ref"], ["native_binding", "native_ref", "desired_identifier"]],
      "desired_numeric_identifier" = [["desired_identifier"]],
      "uid_ref" = [["native_binding", "native_ref"]],
      "name_ref" = [["native_binding", "native_ref"]],
      "type_ref" = [["native_binding", "native_ref"]],
      "description_ref" = [["native_binding", "native_ref"]],
      "version_ref" = [["native_binding", "native_ref"]],
    },
    "variant" = {
      "field" = "native_binding",
      "required" = false,
      "untagged" = {
        "forbidden" = ["native_ref", "uid_ref", "name_ref", "type_ref", "description_ref", "version_ref", "numeric_uid_ref"],
      },
      "cases" = {
        "generating_policy" = ecspect_shared_3,
        "classification_policy" = ecspect_shared_3,
      },
    },
  },
  "record_references" = {
    "requested_policy_generating_policy_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_1, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "rule",
        "variant" = "generating_policy",
      },
    },
    "requested_policy_generating_policy_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_1, {
          "field" = "uid_ref",
        }],
      },
      "target" = {
        "root" = "rule",
        "variant" = "generating_policy",
        "descend" = [{
          "field" = "id",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "requested_policy_generating_policy_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_1, {
          "field" = "name_ref",
        }],
      },
      "target" = {
        "root" = "rule",
        "variant" = "generating_policy",
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_5,
    },
    "requested_policy_generating_policy_type_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_1, {
          "field" = "type_ref",
        }],
      },
      "target" = {
        "root" = "rule",
        "variant" = "generating_policy",
        "descend" = [{
          "field" = "ecspect.definition.type",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 3,
        "field" = "native_ref",
        "target_field" = "ecspect.definition.type",
      },
    },
    "requested_policy_generating_policy_description_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_1, {
          "field" = "description_ref",
        }],
      },
      "target" = {
        "root" = "rule",
        "variant" = "generating_policy",
        "descend" = [{
          "field" = "description",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 3,
        "field" = "native_ref",
        "target_field" = "description",
      },
    },
    "requested_policy_generating_policy_version_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_1, {
          "field" = "version_ref",
        }],
      },
      "target" = {
        "root" = "rule",
        "variant" = "generating_policy",
        "descend" = [{
          "field" = "version",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 3,
        "field" = "native_ref",
        "target_field" = "version",
      },
    },
    "requested_policy_generating_policy_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_1, {
          "field" = "numeric_uid_ref",
        }],
      },
      "target" = {
        "root" = "rule",
        "variant" = "generating_policy",
        "descend" = [{
          "field" = "id",
        }],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_2,
    },
    "requested_policy_classification_policy_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_0, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "classification_policy",
      },
    },
    "requested_policy_classification_policy_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_0, {
          "field" = "uid_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "classification_policy",
        "descend" = [{
          "field" = "id",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "requested_policy_classification_policy_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_0, {
          "field" = "name_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "classification_policy",
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_5,
    },
    "requested_policy_classification_policy_type_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_0, {
          "field" = "type_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "classification_policy",
        "descend" = [{
          "field" = "sub_type",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 3,
        "field" = "native_ref",
        "target_field" = "sub_type",
      },
    },
    "requested_policy_classification_policy_description_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_0, {
          "field" = "description_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "classification_policy",
        "descend" = [{
          "field" = "ecspect.policy",
        }, {
          "field" = "description",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 3,
        "field" = "native_ref",
        "target_field" = "ecspect.policy.description",
      },
    },
    "requested_policy_classification_policy_version_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_0, {
          "field" = "version_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "classification_policy",
        "descend" = [{
          "field" = "ecspect.policy",
        }, {
          "field" = "version",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 3,
        "field" = "native_ref",
        "target_field" = "ecspect.policy.version",
      },
    },
    "requested_policy_classification_policy_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, ecspect_shared_0, {
          "field" = "numeric_uid_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "classification_policy",
        "descend" = [{
          "field" = "raw.uid_numeric",
        }],
        "value_type" = "number",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 3,
        "field" = "native_ref",
        "target_field" = "raw.uid_numeric",
      },
    },
  },
  "record_json_text" = {
    "requested_device_policy_data" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, {
          "field" = "data_json",
        }],
      },
    },
  },
}
