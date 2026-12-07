let ecspect_shared_0 = {"fields"={"pod_uid_ref"={"cardinality"="scalar","required"=true}}} in
let ecspect_shared_1 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_2 = {"root"="labels","dictionary"="values","value_type"="string"} in
let ecspect_shared_3 = {"kind"="source_entry_reference","field"="key_ref","depth"=3} in
# Requested container; complete source slots and their local native rules.
let container_images_component = import "container-images.ncl" in
let container_fingerprints_component = import "container-fingerprints.ncl" in
let key_value_tags_component = import "key-value-tags.ncl" in
{
  "body" = {
    "cardinality" = "scalar",
    "fields" = {
      "native_ref" = {
        "cardinality" = "scalar",
      },
      "uid_ref" = {
        "cardinality" = "scalar",
      },
      "name_ref" = {
        "cardinality" = "scalar",
      },
      "runtime_ref" = {
        "cardinality" = "scalar",
      },
      "network_driver" = ecspect_shared_1,
      "image_size" = {
        "cardinality" = "scalar",
        "minimum" = -9223372036854775808,
        "maximum" = 9223372036854775807,
      },
      "orchestrator_ref" = {
        "cardinality" = "scalar",
      },
      "pod_uid_ref" = {
        "cardinality" = "scalar",
      },
      "tag_ref" = {
        "cardinality" = "scalar",
      },
      "atomic_labels" = {
        "cardinality" = "array",
      },
      "label_refs" = {
        "cardinality" = "array",
      },
      "tags" = {
        "cardinality" = "array",
        "fields" = {
          "key_ref" = {
            "cardinality" = "scalar",
            "required" = true,
          },
          "value_ref" = {
            "cardinality" = "scalar",
          },
          "values_refs" = {
            "cardinality" = "array",
          },
        },
        "any_of" = [["value_ref"], ["values_refs"]],
      },
      "image" = container_images_component.body,
      "fingerprint" = container_fingerprints_component.body,
      "pod_binding" = {
        "cardinality" = "scalar",
        "allowed_values" = ["kubernetes", "orchestrator_administered", "orchestrator_resource", "entity_target"],
      },
      "tag_metadata_ref" = {
        "cardinality" = "scalar",
      },
      "desired_identifier" = ecspect_shared_1,
      "desired_name" = ecspect_shared_1,
      "desired_runtime" = ecspect_shared_1,
      "desired_network_driver" = ecspect_shared_1,
      "desired_orchestrator" = ecspect_shared_1,
      "desired_execution_unit" = {
        "cardinality" = "scalar",
        "min_length" = 0,
        "lexical" = "uuid",
      },
      "desired_tag" = ecspect_shared_1,
      "desired_labels" = {
        "cardinality" = "array",
      },
      "desired_tags" = key_value_tags_component.body,
      "entity_ref" = {
        "cardinality" = "scalar",
      },
      "entity_uid_ref" = {
        "cardinality" = "scalar",
      },
      "entity_name_ref" = {
        "cardinality" = "scalar",
      },
      "size_native_ref" = {
        "cardinality" = "scalar",
      },
      "image_size_ref" = {
        "cardinality" = "scalar",
      },
    },
    "any_of" = [["uid_ref"], ["name_ref"], ["desired_identifier"], ["desired_name"], ["entity_uid_ref"], ["entity_name_ref"]],
    "not_together" = [["atomic_labels", "label_refs"], ["tag_ref", "tag_metadata_ref"], ["uid_ref", "desired_identifier"], ["name_ref", "desired_name"], ["runtime_ref", "desired_runtime"], ["network_driver", "desired_network_driver"], ["orchestrator_ref", "desired_orchestrator"], ["pod_uid_ref", "desired_execution_unit"], ["tag_ref", "desired_tag"], ["tag_metadata_ref", "desired_tag"], ["atomic_labels", "desired_labels"], ["label_refs", "desired_labels"], ["tags", "desired_tags"], ["uid_ref", "entity_uid_ref"], ["entity_uid_ref", "desired_identifier"], ["name_ref", "entity_name_ref"], ["entity_name_ref", "desired_name"], ["image_size", "image_size_ref"]],
    "variant" = {
      "field" = "pod_binding",
      "required" = false,
      "untagged" = {
      },
      "cases" = {
        "kubernetes" = ecspect_shared_0,
        "orchestrator_administered" = ecspect_shared_0,
        "orchestrator_resource" = ecspect_shared_0,
        "entity_target" = ecspect_shared_0,
      },
    },
    "dependent_any_of" = {
      "uid_ref" = [["native_ref"]],
      "name_ref" = [["native_ref"]],
      "runtime_ref" = [["native_ref"]],
      "tag_ref" = [["native_ref"]],
      "entity_uid_ref" = [["entity_ref"]],
      "entity_name_ref" = [["entity_ref"]],
      "image_size_ref" = [["size_native_ref"]],
      "size_native_ref" = [["image_size_ref"]],
    },
  },
  "record_references" = {
    "requested_device_container_native" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "container",
      },
    },
    "requested_device_container_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "uid_ref",
        }],
      },
      "target" = {
        "root" = "container",
        "descend" = [{
          "field" = "id",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "native_ref",
        "target_field" = "id",
      },
    },
    "requested_device_container_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "name_ref",
        }],
      },
      "target" = {
        "root" = "container",
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "native_ref",
        "target_field" = "name",
      },
    },
    "requested_device_container_runtime_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "runtime_ref",
        }],
      },
      "target" = {
        "root" = "container",
        "descend" = [{
          "field" = "runtime",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "native_ref",
        "target_field" = "runtime",
      },
    },
    "requested_device_container_tag" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "tag_ref",
        }],
      },
      "target" = {
        "root" = "container",
        "descend" = [{
          "field" = "image",
        }, {
          "field" = "tag",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "native_ref",
        "target_field" = "image.tag",
      },
    },
    "requested_device_container_orchestrator" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "orchestrator_ref",
        }],
      },
      "target" = {
        "root" = "orchestrator",
        "descend" = [{
          "field" = "type",
        }],
        "value_type" = "string",
      },
    },
    "requested_device_container_pod" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
          "variant" = {
            "cases" = ["kubernetes"],
            "untagged" = true,
          },
        }, {
          "field" = "pod_uid_ref",
        }],
      },
      "target" = {
        "root" = "k8s.pod.uid",
        "value_type" = "string",
      },
    },
    "requested_device_container_labels" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "label_refs",
        }],
      },
      "target" = {
        "root" = "orchestrator",
        "descend" = [{
          "field" = "resource",
        }, {
          "field" = "label",
        }],
        "value_type" = "string",
      },
    },
    "requested_device_container_tag_key" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "tags",
        }, {
          "field" = "key_ref",
        }],
      },
      "target" = {
        "root" = "labels",
        "dictionary" = "keys",
        "value_type" = "string",
      },
    },
    "requested_device_container_tag_value_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "tags",
        }, {
          "field" = "value_ref",
        }],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_3,
    },
    "requested_device_container_tag_values_refs" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "tags",
        }, {
          "field" = "values_refs",
        }],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_3,
    },
    "requested_device_container_targeted_execution_unit" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
          "variant" = "orchestrator_resource",
        }, {
          "field" = "pod_uid_ref",
        }],
      },
      "target" = {
        "root" = "orchestrator",
        "descend" = [{
          "field" = "resource",
        }, {
          "field" = "id",
        }],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "uuid",
        },
      },
    },
    "requested_device_container_administered_execution_unit" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
          "variant" = "orchestrator_administered",
        }, {
          "field" = "pod_uid_ref",
        }],
      },
      "target" = {
        "root" = "orchestrator",
        "descend" = [{
          "field" = "entity.relationships.administers.entity.id",
        }],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "uuid",
        },
      },
    },
    "requested_device_container_legacy_tag_metadata" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "tag_metadata_ref",
        }],
      },
      "target" = ecspect_shared_2,
    },
    "requested_generic_container_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "entity_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
      },
    },
    "requested_generic_container_entity_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "entity_uid_ref",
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
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "entity_ref",
        "target_field" = "id",
      },
    },
    "requested_generic_container_entity_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "entity_name_ref",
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
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "entity_ref",
        "target_field" = "name",
      },
    },
    "requested_container_size_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "size_native_ref",
        }],
      },
      "target" = {
        "root" = "file",
        "variant" = {
          "cases" = ["observable_file", "related_file", "source_file", "infected_file"],
          "untagged" = true,
        },
        "alternatives" = [{
          "root" = "package",
        }],
      },
    },
    "requested_container_size_value" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image_size_ref",
        }],
      },
      "target" = {
        "root" = "file",
        
        "descend" = [{
          "field" = "size",
        }],
        "value_type" = "number",
        "alternatives" = [{
          "root" = "package",
          "descend" = [{
            "field" = "size",
          }],
          "value_type" = "number",
        }],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "size_native_ref",
        "target_field" = "size",
      },
    },
    "requested_execution_unit_target" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
          "variant" = "entity_target",
        }, {
          "field" = "pod_uid_ref",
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
        "predicates" = {
          "lexical" = "uuid",
        },
      },
    },
  },
  "record_json_text" = {
  },
}
