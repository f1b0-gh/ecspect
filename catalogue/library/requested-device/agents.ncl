let ecspect_shared_0 = {"kind"="source_ancestor_reference","depth"=2,"field"="native_ref","target_field"="id"} in
let ecspect_shared_1 = {"native_ref"={"cardinality"="scalar","required"=true}} in
let ecspect_shared_2 = {"kind"="source_ancestor_reference","depth"=2,"field"="native_ref","target_field"="version"} in
let ecspect_shared_3 = {"kind"="source_ancestor_reference","depth"=2,"field"="native_ref","target_field"="name"} in
let ecspect_shared_4 = {"field"="agents","variant"="observer_serial"} in
let ecspect_shared_5 = {"field"="agents","variant"="observer_uid"} in
let ecspect_shared_6 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_7 = {"root"="observer.name","value_type"="string","alternatives"=[{"root"="observer.product","value_type"="string"}]} in
let ecspect_shared_8 = {"field"="agents","variant"="origin_service"} in
let ecspect_shared_9 = {"field"="agents","variant"="target_service"} in
let ecspect_shared_10 = {"field"="agents","variant"="service"} in
let ecspect_shared_11 = {"field"="agents","variant"="agent"} in
let ecspect_shared_12 = {"kind"="source_ancestor_reference_fields","depth"=2,"field"="native_ref","target_fields"=["name","product"]} in
let ecspect_shared_13 = {"kind"="source_ancestor_reference","depth"=2,"field"="native_ref","target_field"="ecspect.sensor.uid"} in
let ecspect_shared_14 = {"kind"="source_ancestor_reference","depth"=2,"field"="native_ref","target_field"="serial_number"} in
let ecspect_shared_15 = {"root"="service.origin","descend"=[{"field"="id"}],"value_type"="string"} in
let ecspect_shared_16 = {"root"="service.target","descend"=[{"field"="id"}],"value_type"="string"} in
let ecspect_shared_17 = {"kind"="source_ancestor_reference","depth"=2,"field"="native_ref","target_field"="vendor"} in
let ecspect_shared_18 = {"field"="agents","variant"="installed_package"} in
let ecspect_shared_19 = {"field"="agents","variant"="entity_target"} in
let ecspect_shared_20 = {"root"="observer.ecspect.sensor.uid","value_type"="string"} in
let ecspect_shared_21 = {"root"="observer.serial_number","value_type"="string"} in
let ecspect_shared_22 = {"root"="observer.version","value_type"="string"} in
let ecspect_shared_23 = {"root"="observer.vendor","value_type"="string"} in
let ecspect_shared_24 = {"root"="service.id","value_type"="string"} in
# Requested agents; complete source slots and their local native rules.
let agent_policies_component = import "agent-policies.ncl" in
{
  "body" = {
    "cardinality" = "array",
    "fields" = {
      "native_binding" = {
        "cardinality" = "scalar",
        "allowed_values" = ["agent", "observer_uid", "observer_serial", "service", "origin_service", "target_service", "entity_target", "installed_package"],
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
      "version_ref" = {
        "cardinality" = "scalar",
      },
      "vendor_ref" = {
        "cardinality" = "scalar",
      },
      "alternate_uid_ref" = {
        "cardinality" = "scalar",
      },
      "desired_identifier" = ecspect_shared_6,
      "desired_name" = ecspect_shared_6,
      "desired_version" = ecspect_shared_6,
      "desired_vendor_name" = ecspect_shared_6,
      "contextual_uid" = ecspect_shared_6,
      "desired_contextual_uid" = ecspect_shared_6,
      "capability_category" = {
        "cardinality" = "scalar",
        "allowed_values" = ["endpoint_detection_response", "data_loss_prevention", "backup_recovery", "performance_observability", "vulnerability_management", "log_forwarding", "mobile_device_management", "configuration_management", "remote_access"],
      },
      "unmapped_category_code" = {
        "cardinality" = "scalar",
        "allowed_values" = [0, 99],
      },
      "category_label" = ecspect_shared_6,
      "vendor_organization_ref" = {
        "cardinality" = "scalar",
      },
      "vendor_organization_name_ref" = {
        "cardinality" = "scalar",
      },
      "policies" = agent_policies_component.body,
    },
    "any_of" = [["uid_ref"], ["name_ref"], ["desired_identifier"], ["desired_name"]],
    "not_together" = [["capability_category", "unmapped_category_code"], ["uid_ref", "desired_identifier"], ["name_ref", "desired_name"], ["version_ref", "desired_version"], ["vendor_ref", "vendor_organization_name_ref"], ["vendor_ref", "desired_vendor_name"], ["vendor_organization_name_ref", "desired_vendor_name"], ["alternate_uid_ref", "contextual_uid"], ["alternate_uid_ref", "desired_contextual_uid"], ["contextual_uid", "desired_contextual_uid"]],
    "dependent_any_of" = {
      "uid_ref" = [["native_binding", "native_ref"]],
      "name_ref" = [["native_binding", "native_ref"]],
      "version_ref" = [["native_binding", "native_ref"]],
      "vendor_ref" = [["native_binding", "native_ref"]],
      "alternate_uid_ref" = [["native_binding", "native_ref"]],
      "vendor_organization_name_ref" = [["vendor_organization_ref"]],
      "vendor_organization_ref" = [["vendor_organization_name_ref"]],
    },
    "variant" = {
      "field" = "native_binding",
      "required" = false,
      "untagged" = {
        "forbidden" = ["native_ref", "uid_ref", "name_ref", "version_ref", "vendor_ref", "alternate_uid_ref"],
      },
      "cases" = {
        "agent" = {
          "fields" = ecspect_shared_1,
          "forbidden" = ["vendor_ref"],
        },
        "observer_uid" = {
          "fields" = ecspect_shared_1,
          "forbidden" = [],
        },
        "observer_serial" = {
          "fields" = ecspect_shared_1,
          "forbidden" = [],
        },
        "service" = {
          "fields" = ecspect_shared_1,
          "forbidden" = ["vendor_ref"],
        },
        "origin_service" = {
          "fields" = ecspect_shared_1,
          "forbidden" = ["vendor_ref"],
        },
        "target_service" = {
          "fields" = ecspect_shared_1,
          "forbidden" = ["vendor_ref"],
        },
        "entity_target" = {
          "fields" = ecspect_shared_1,
          "forbidden" = ["version_ref", "vendor_ref", "alternate_uid_ref"],
        },
        "installed_package" = {
          "fields" = ecspect_shared_1,
          "forbidden" = ["uid_ref", "vendor_ref", "alternate_uid_ref"],
        },
      },
    },
  },
  "record_references" = {
    "requested_device_agent_observation_agent_native" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_11, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "agent",
      },
    },
    "requested_device_agent_observation_agent_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_11, {
          "field" = "uid_ref",
        }],
      },
      "target" = {
        "root" = "agent",
        "value_type" = "string",
        "descend" = [{
          "field" = "id",
        }],
      },
      "within" = ecspect_shared_0,
    },
    "requested_device_agent_observation_agent_name" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_11, {
          "field" = "name_ref",
        }],
      },
      "target" = {
        "root" = "agent",
        "value_type" = "string",
        "descend" = [{
          "field" = "name",
        }],
        "alternatives" = [{
          "root" = "agent",
          "descend" = [{
            "field" = "type",
          }],
          "value_type" = "string",
        }],
      },
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "depth" = 2,
        "field" = "native_ref",
        "target_fields" = ["name", "type"],
      },
    },
    "requested_device_agent_observation_agent_alternate_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_11, {
          "field" = "alternate_uid_ref",
        }],
      },
      "target" = {
        "root" = "agent",
        "descend" = [{
          "field" = "id",
        }],
        "value_type" = "string",
        "alternatives" = [{
          "root" = "agent",
          "descend" = [{
            "field" = "ephemeral_id",
          }],
          "value_type" = "string",
        }],
      },
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "depth" = 2,
        "field" = "native_ref",
        "target_fields" = ["id", "ephemeral_id"],
      },
    },
    "requested_device_agent_observation_agent_version" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_11, {
          "field" = "version_ref",
        }],
      },
      "target" = {
        "root" = "agent",
        "descend" = [{
          "field" = "version",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "requested_device_agent_observation_observer_uid_native" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_5, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "observer",
      },
    },
    "requested_device_agent_observation_observer_uid_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_5, {
          "field" = "uid_ref",
        }],
      },
      "target" = ecspect_shared_20,
      "within" = ecspect_shared_13,
    },
    "requested_device_agent_observation_observer_uid_name" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_5, {
          "field" = "name_ref",
        }],
      },
      "target" = ecspect_shared_7,
      "within" = ecspect_shared_12,
    },
    "requested_device_agent_observation_observer_uid_vendor" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_5, {
          "field" = "vendor_ref",
        }],
      },
      "target" = ecspect_shared_23,
      "within" = ecspect_shared_17,
    },
    "requested_device_agent_observation_observer_uid_version" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_5, {
          "field" = "version_ref",
        }],
      },
      "target" = ecspect_shared_22,
      "within" = ecspect_shared_2,
    },
    "requested_device_agent_observation_observer_serial_native" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_4, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "observer",
      },
    },
    "requested_device_agent_observation_observer_serial_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_4, {
          "field" = "uid_ref",
        }],
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_14,
    },
    "requested_device_agent_observation_observer_serial_name" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_4, {
          "field" = "name_ref",
        }],
      },
      "target" = ecspect_shared_7,
      "within" = ecspect_shared_12,
    },
    "requested_device_agent_observation_observer_serial_vendor" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_4, {
          "field" = "vendor_ref",
        }],
      },
      "target" = ecspect_shared_23,
      "within" = ecspect_shared_17,
    },
    "requested_device_agent_observation_observer_serial_version" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_4, {
          "field" = "version_ref",
        }],
      },
      "target" = ecspect_shared_22,
      "within" = ecspect_shared_2,
    },
    "requested_device_agent_observation_service_native" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_10, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "service",
      },
    },
    "requested_device_agent_observation_service_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_10, {
          "field" = "uid_ref",
        }],
      },
      "target" = ecspect_shared_24,
      "within" = ecspect_shared_0,
    },
    "requested_device_agent_observation_service_name" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_10, {
          "field" = "name_ref",
        }],
      },
      "target" = {
        "root" = "service.name",
        "value_type" = "string",
      },
      "within" = ecspect_shared_3,
    },
    "requested_device_agent_observation_service_version" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_10, {
          "field" = "version_ref",
        }],
      },
      "target" = {
        "root" = "service.version",
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "requested_device_agent_observation_origin_service_native" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_8, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "service.origin",
      },
    },
    "requested_device_agent_observation_origin_service_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_8, {
          "field" = "uid_ref",
        }],
      },
      "target" = ecspect_shared_15,
      "within" = ecspect_shared_0,
    },
    "requested_device_agent_observation_origin_service_name" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_8, {
          "field" = "name_ref",
        }],
      },
      "target" = {
        "root" = "service.origin",
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_3,
    },
    "requested_device_agent_observation_origin_service_version" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_8, {
          "field" = "version_ref",
        }],
      },
      "target" = {
        "root" = "service.origin",
        "descend" = [{
          "field" = "version",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "requested_device_agent_observation_target_service_native" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_9, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "service.target",
      },
    },
    "requested_device_agent_observation_target_service_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_9, {
          "field" = "uid_ref",
        }],
      },
      "target" = ecspect_shared_16,
      "within" = ecspect_shared_0,
    },
    "requested_device_agent_observation_target_service_name" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_9, {
          "field" = "name_ref",
        }],
      },
      "target" = {
        "root" = "service.target",
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_3,
    },
    "requested_device_agent_observation_target_service_version" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_9, {
          "field" = "version_ref",
        }],
      },
      "target" = {
        "root" = "service.target",
        "descend" = [{
          "field" = "version",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "requested_device_agent_observation_observer_uid_alternate_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_5, {
          "field" = "alternate_uid_ref",
        }],
      },
      "target" = ecspect_shared_20,
      "within" = ecspect_shared_13,
    },
    "requested_device_agent_observation_observer_serial_alternate_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_4, {
          "field" = "alternate_uid_ref",
        }],
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_14,
    },
    "requested_device_agent_observation_service_alternate_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_10, {
          "field" = "alternate_uid_ref",
        }],
      },
      "target" = ecspect_shared_24,
      "within" = ecspect_shared_0,
    },
    "requested_device_agent_observation_origin_service_alternate_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_8, {
          "field" = "alternate_uid_ref",
        }],
      },
      "target" = ecspect_shared_15,
      "within" = ecspect_shared_0,
    },
    "requested_device_agent_observation_target_service_alternate_uid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_9, {
          "field" = "alternate_uid_ref",
        }],
      },
      "target" = ecspect_shared_16,
      "within" = ecspect_shared_0,
    },
    "requested_agent_entity_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_19, {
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
    "requested_agent_entity_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_19, {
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
      "within" = ecspect_shared_0,
    },
    "requested_agent_entity_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_19, {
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
      "within" = ecspect_shared_3,
    },
    "requested_agent_installed_package_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_18, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "package",
      },
    },
    "requested_agent_package_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_18, {
          "field" = "name_ref",
        }],
      },
      "target" = {
        "root" = "package",
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_3,
    },
    "requested_agent_package_version_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, ecspect_shared_18, {
          "field" = "version_ref",
        }],
      },
      "target" = {
        "root" = "package",
        "descend" = [{
          "field" = "version",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "requested_agent_vendor_organization_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "vendor_organization_ref",
        }],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_organization",
      },
    },
    "requested_agent_vendor_organization_name" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "agents",
        }, {
          "field" = "vendor_organization_name_ref",
        }],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_organization",
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "vendor_organization_ref",
        "target_field" = "name",
      },
    },
  },
  "record_json_text" = {
  },
}
