let ecspect_shared_0 = {"field"="group","variant"="administrative"} in
let ecspect_shared_1 = {"kind"="source_ancestor_reference","depth"=4,"field"="native_ref","target_field"="id"} in
let ecspect_shared_2 = {"field"="group","variant"="logical_target"} in
let ecspect_shared_3 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_4 = {"root"="group","variant"="policy_group","descend"=[{"field"="id"}],"value_type"="string"} in
let ecspect_shared_5 = {"kind"="source_ancestor_reference","depth"=4,"field"="native_ref","target_field"="name"} in
let ecspect_shared_6 = [{"field"="entity.attributes.permissions"}] in
let ecspect_shared_7 = {"cardinality"="scalar","required"=true} in
# Requested agent policy groups; complete source slots and their local native rules.
let privilege_refs_rule = {cardinality="array",} in
let permission_owner_rule = { cardinality = "scalar" } in
{
  "body" = {
    "cardinality" = "scalar",
    "fields" = {
      "native_binding" = {
        "cardinality" = "scalar",
        "allowed_values" = ["administrative", "logical_target"],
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
      "domain_ref" = {
        "cardinality" = "scalar",
      },
      "type_ref" = {
        "cardinality" = "scalar",
      },
      "alternate_uid_ref" = {
        "cardinality" = "scalar",
      },
      "numeric_uid_ref" = {
        "cardinality" = "scalar",
      },
      "description_ref" = {
        "cardinality" = "scalar",
      },
      "permission_owner_ref" = permission_owner_rule,
      "desired_identifier" = ecspect_shared_3,
      "desired_name" = ecspect_shared_3,
      "desired_domain" = ecspect_shared_3,
      "desired_type" = ecspect_shared_3,
      "desired_alternate_identifier" = ecspect_shared_3,
      "desired_description" = ecspect_shared_3,
      "description" = ecspect_shared_3,
      "namespace" = ecspect_shared_3,
      "desired_numeric_identifier" = {
        "cardinality" = "scalar",
        "minimum" = -9223372036854775808,
        "maximum" = 9223372036854775807,
      },
      "privilege_refs" = privilege_refs_rule,
      "desired_privileges" = {
        "cardinality" = "array",
      },
      "empty_privileges" = {
        "cardinality" = "array",
        "max_items" = 0,
      },
    },
    "any_of" = [["uid_ref"], ["name_ref"], ["desired_identifier"], ["desired_name"]],
    "not_together" = [["uid_ref", "desired_identifier"], ["name_ref", "desired_name"], ["domain_ref", "desired_domain"], ["type_ref", "desired_type"], ["alternate_uid_ref", "desired_alternate_identifier"], ["numeric_uid_ref", "desired_numeric_identifier"], ["description_ref", "desired_description"], ["description", "desired_description"], ["description_ref", "description"], ["domain_ref", "namespace"], ["namespace", "desired_domain"], ["privilege_refs", "desired_privileges"], ["privilege_refs", "empty_privileges"], ["desired_privileges", "empty_privileges"]],
    "dependent_any_of" = {
      "desired_numeric_identifier" = [["desired_identifier"]],
      "numeric_uid_ref" = [["native_binding", "native_ref", "uid_ref"], ["native_binding", "native_ref", "desired_identifier"]],
      "uid_ref" = [["native_binding", "native_ref"]],
      "name_ref" = [["native_binding", "native_ref"]],
      "domain_ref" = [["native_binding", "native_ref"]],
      "type_ref" = [["native_binding", "native_ref"]],
      "alternate_uid_ref" = [["native_binding", "native_ref"]],
      "description_ref" = [["native_binding", "native_ref"]],
      "privilege_refs" = [["native_binding", "native_ref"]],
    },
    "variant" = {
      "field" = "native_binding",
      "required" = false,
      "untagged" = {
        "forbidden" = ["native_ref", "uid_ref", "name_ref", "domain_ref", "type_ref", "alternate_uid_ref", "numeric_uid_ref", "description_ref", "privilege_refs", "permission_owner_ref"],
      },
      "cases" = {
        "administrative" = {
          "fields" = {
            "privilege_refs" = privilege_refs_rule,
            "permission_owner_ref" = permission_owner_rule,
            "native_ref" = ecspect_shared_7,
          },
          "forbidden" = ["description", "namespace"],
          "dependent_any_of" = {
            "privilege_refs" = [["permission_owner_ref"]],
          },
        },
        "logical_target" = {
          "fields" = {
            "native_ref" = ecspect_shared_7,
          },
          "forbidden" = ["domain_ref", "description_ref", "permission_owner_ref"],
        },
      },
    },
  },
  "record_references" = {
    "requested_policy_group_administrative_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_0, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "group",
        "variant" = "policy_group",
      },
    },
    "requested_policy_group_administrative_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_0, {
          "field" = "uid_ref",
        }],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_1,
    },
    "requested_policy_group_administrative_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_0, {
          "field" = "name_ref",
        }],
      },
      "target" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_5,
    },
    "requested_policy_group_administrative_domain_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_0, {
          "field" = "domain_ref",
        }],
      },
      "target" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = [{
          "field" = "domain",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 4,
        "field" = "native_ref",
        "target_field" = "domain",
      },
    },
    "requested_policy_group_administrative_type_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_0, {
          "field" = "type_ref",
        }],
      },
      "target" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = [{
          "field" = "ecspect.group",
        }, {
          "field" = "type",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 4,
        "field" = "native_ref",
        "target_field" = "ecspect.group.type",
      },
    },
    "requested_policy_group_administrative_description_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_0, {
          "field" = "description_ref",
        }],
      },
      "target" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = [{
          "field" = "ecspect.group",
        }, {
          "field" = "description",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 4,
        "field" = "native_ref",
        "target_field" = "ecspect.group.description",
      },
    },
    "requested_policy_group_administrative_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_0, {
          "field" = "alternate_uid_ref",
        }],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_1,
    },
    "requested_policy_group_administrative_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_0, {
          "field" = "numeric_uid_ref",
        }],
      },
      "target" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = [{
          "field" = "id",
        }],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_1,
    },
    "requested_policy_group_logical_target_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_2, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
      },
    },
    "requested_policy_group_logical_target_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_2, {
          "field" = "uid_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
        "descend" = [{
          "field" = "id",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "requested_policy_group_logical_target_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_2, {
          "field" = "name_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_5,
    },
    "requested_policy_group_logical_target_type_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_2, {
          "field" = "type_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
        "descend" = [{
          "field" = "sub_type",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 4,
        "field" = "native_ref",
        "target_field" = "sub_type",
      },
    },
    "requested_policy_group_logical_target_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_2, {
          "field" = "alternate_uid_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
        "descend" = [{
          "field" = "raw.uid_alt",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 4,
        "field" = "native_ref",
        "target_field" = "raw.uid_alt",
      },
    },
    "requested_policy_group_logical_target_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_2, {
          "field" = "numeric_uid_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
        "descend" = [{
          "field" = "raw.uid_numeric",
        }],
        "value_type" = "number",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 4,
        "field" = "native_ref",
        "target_field" = "raw.uid_numeric",
      },
    },
    "requested_policy_group_right" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_0, {
          "field" = "privilege_refs",
        }],
      },
      "target" = {
        "root" = "user.entity.attributes.permissions",
        "value_type" = "string",
        "alternatives" = [{
          "root" = "user.target",
          "value_type" = "string",
          "descend" = ecspect_shared_6,
        }, {
          "root" = "user.effective",
          "value_type" = "string",
          "descend" = ecspect_shared_6,
        }, {
          "root" = "service.entity.attributes.permissions",
          "value_type" = "string",
        }, {
          "root" = "service.origin",
          "value_type" = "string",
          "descend" = ecspect_shared_6,
        }, {
          "root" = "service.target",
          "value_type" = "string",
          "descend" = ecspect_shared_6,
        }],
      },
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "depth" = 4,
        "field" = "permission_owner_ref",
        "target_fields" = ["entity.attributes.permissions", "attributes.permissions"],
      },
    },
    "requested_policy_group_permission_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_0, {
          "field" = "permission_owner_ref",
        }],
      },
      "target" = {
        "root" = "user",
        "alternatives" = [{
          "root" = "user.target",
        }, {
          "root" = "user.effective",
        }, {
          "root" = "service",
        }, {
          "root" = "service.origin",
        }, {
          "root" = "service.target",
        }],
      },
    },
    "requested_logical_policy_group_right" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "policies",
        }, ecspect_shared_2, {
          "field" = "privilege_refs",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
        "descend" = [{
          "field" = "attributes.permissions",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 4,
        "field" = "native_ref",
        "target_field" = "attributes.permissions",
      },
    },
  },
  "record_json_text" = {
  },
}
