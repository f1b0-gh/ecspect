let ecspect_shared_0 = {"fields"={"uid_hash_ref"={"cardinality"="scalar","required"=true}}} in
let ecspect_shared_1 = {"root"="container","descend"=[{"field"="labels"}],"dictionary"="values","value_type"="string"} in
let ecspect_shared_2 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_3 = {"kind"="source_ancestor_reference","depth"=3,"field"="native_ref","target_field"="image.hash.all"} in
let ecspect_shared_4 = {"kind"="source_ancestor_reference","depth"=3,"field"="native_ref","target_field"="image.id"} in
let ecspect_shared_5 = {"cases"=["observable_file","related_file","source_file","infected_file"],"untagged"=true} in
let ecspect_shared_6 = {"kind"="source_entry_reference","field"="key_ref","depth"=4} in
let ecspect_shared_7 = [{"field"="image"},{"field"="hash.all"}] in
let ecspect_shared_8 = [{"field"="image"},{"field"="id"}] in
# Requested container images; complete source slots and their local native rules.
let key_value_tags_component = import "key-value-tags.ncl" in
{
  "body" = {
    "cardinality" = "scalar",
    "fields" = {
      "uid_ref" = {
        "cardinality" = "scalar",
      },
      "uid_hash_ref" = {
        "cardinality" = "scalar",
      },
      "uid_numeric_ref" = {
        "cardinality" = "scalar",
      },
      "name_ref" = {
        "cardinality" = "scalar",
      },
      "path_ref" = {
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
      "uid_hash_form" = ecspect_shared_2,
      "native_ref" = {
        "cardinality" = "scalar",
      },
      "desired_identifier" = ecspect_shared_2,
      "desired_name" = ecspect_shared_2,
      "desired_path" = ecspect_shared_2,
      "desired_tag" = ecspect_shared_2,
      "numeric_identifier" = {
        "cardinality" = "scalar",
        "minimum" = -9223372036854775808,
        "maximum" = 9223372036854775807,
      },
      "desired_labels" = {
        "cardinality" = "array",
      },
      "desired_tags" = key_value_tags_component.body,
      "file_ref" = {
        "cardinality" = "scalar",
      },
      "entity_ref" = {
        "cardinality" = "scalar",
      },
      "entity_uid_ref" = {
        "cardinality" = "scalar",
      },
      "entity_name_ref" = {
        "cardinality" = "scalar",
      },
      "entity_numeric_uid_ref" = {
        "cardinality" = "scalar",
      },
    },
    "one_of" = [["uid_ref"], ["uid_hash_ref"], ["desired_identifier"], ["entity_uid_ref"]],
    "not_together" = [["atomic_labels", "label_refs"], ["name_ref", "desired_name"], ["path_ref", "desired_path"], ["tag_ref", "desired_tag"], ["atomic_labels", "desired_labels"], ["label_refs", "desired_labels"], ["tags", "desired_tags"], ["uid_numeric_ref", "numeric_identifier"], ["uid_ref", "entity_uid_ref"], ["entity_uid_ref", "desired_identifier"], ["name_ref", "entity_name_ref"], ["entity_name_ref", "desired_name"], ["uid_hash_ref", "entity_uid_ref"], ["entity_numeric_uid_ref", "uid_numeric_ref"], ["entity_numeric_uid_ref", "numeric_identifier"]],
    "variant" = {
      "field" = "uid_hash_form",
      "required" = false,
      "cases" = {
        "full_digest" = ecspect_shared_0,
        "digest_value" = ecspect_shared_0,
      },
      "untagged" = {
      },
    },
    "dependent_any_of" = {
      "numeric_identifier" = [["desired_identifier"]],
      "uid_numeric_ref" = [["native_ref"]],
      "uid_ref" = [["native_ref"]],
      "uid_hash_ref" = [["native_ref"]],
      "name_ref" = [["native_ref"]],
      "tag_ref" = [["native_ref"]],
      "path_ref" = [["file_ref"]],
      "file_ref" = [["path_ref"]],
      "entity_uid_ref" = [["entity_ref"]],
      "entity_name_ref" = [["entity_ref"]],
      "entity_numeric_uid_ref" = [["entity_ref", "entity_uid_ref"]],
    },
  },
  "record_references" = {
    "requested_device_container_image_labels" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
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
    "requested_device_container_image_tag_key" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
        }, {
          "field" = "tags",
        }, {
          "field" = "key_ref",
        }],
      },
      "target" = {
        "root" = "container",
        "descend" = [{
          "field" = "labels",
        }],
        "dictionary" = "keys",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_dictionary_reference",
        "depth" = 3,
        "field" = "native_ref",
        "target_field" = "labels",
      },
    },
    "requested_device_container_image_tag_value_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
        }, {
          "field" = "tags",
        }, {
          "field" = "value_ref",
        }],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_6,
    },
    "requested_device_container_image_tag_values_refs" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
        }, {
          "field" = "tags",
        }, {
          "field" = "values_refs",
        }],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_6,
    },
    "requested_device_container_image_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
        }, {
          "field" = "uid_ref",
        }],
      },
      "target" = {
        "root" = "container",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
      },
      "within" = ecspect_shared_4,
    },
    "requested_device_container_image_uid_numeric_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
        }, {
          "field" = "uid_numeric_ref",
        }],
      },
      "target" = {
        "root" = "container",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_4,
    },
    "requested_device_container_image_uid_hash_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
        }, {
          "field" = "uid_hash_ref",
        }],
      },
      "target" = {
        "root" = "container",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      },
      "within" = ecspect_shared_3,
    },
    "requested_device_container_image_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
        }, {
          "field" = "name_ref",
        }],
      },
      "target" = {
        "root" = "container",
        "descend" = [{
          "field" = "image",
        }, {
          "field" = "name",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 3,
        "field" = "native_ref",
        "target_field" = "image.name",
      },
    },
    "requested_device_container_image_tag_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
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
        "depth" = 3,
        "field" = "native_ref",
        "target_field" = "image.tag",
      },
    },
    "requested_device_container_image_path" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
        }, {
          "field" = "path_ref",
        }],
      },
      "target" = {
        "root" = "file",
        "variant" = ecspect_shared_5,
        "descend" = [{
          "field" = "path",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 3,
        "field" = "file_ref",
        "target_field" = "path",
      },
    },
    "requested_device_container_image_interpreted_hash" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
          "variant" = {
            "cases" = ["full_digest", "digest_value"],
          },
        }, {
          "field" = "uid_hash_ref",
        }],
      },
      "target" = {
        "root" = "container",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "algorithm_prefixed_hash",
        },
      },
      "within" = ecspect_shared_3,
    },
    "requested_container_image_file_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
        }, {
          "field" = "file_ref",
        }],
      },
      "target" = {
        "root" = "file",
        "variant" = ecspect_shared_5,
      },
    },
    "requested_container_image_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
        }, {
          "field" = "native_ref",
        }],
      },
      "target" = {
        "root" = "container",
      },
    },
    "requested_generic_container_image_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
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
    "requested_generic_container_image_entity_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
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
        "depth" = 3,
        "field" = "entity_ref",
        "target_field" = "id",
      },
    },
    "requested_generic_container_image_entity_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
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
        "depth" = 3,
        "field" = "entity_ref",
        "target_field" = "name",
      },
    },
    "requested_generic_container_image_numeric" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [{
          "field" = "desired_device",
        }, {
          "field" = "container",
        }, {
          "field" = "image",
        }, {
          "field" = "entity_numeric_uid_ref",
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
        "depth" = 3,
        "field" = "entity_ref",
        "target_field" = "raw.uid_numeric",
      },
    },
  },
  "record_json_text" = {
  },
}
