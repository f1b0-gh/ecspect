# Complete module body; containing callers choose only root presence.
fun required_body =>
{
  "fields" = {
    "ecspect.target.module" = {
      "fields" = {
        "base_address" = {
          "cardinality" = "scalar",
        },
        "start_address" = {
          "cardinality" = "scalar",
        },
        "function_name" = {
          "cardinality" = "scalar",
        },
        "load_type" = {
          "cardinality" = "scalar",
        },
        "load_type_label" = {
          "cardinality" = "scalar",
        },
        "unmapped_load_type_code" = {
          "cardinality" = "scalar",
          "allowed_values" = [0, 99],
        },
        "invocation_ref" = {
          "cardinality" = "scalar",
        },
        "file_ref" = {
          "cardinality" = "scalar",
        },
      },
      "any_of" = [
        ["load_type"],
        ["function_name"],
        ["unmapped_load_type_code"],
      ],
      "not_together" = [
        ["load_type", "unmapped_load_type_code"],
      ],
    } & (if required_body then {required = true} else {}),
    "ecspect.target.module_invocation" = {
      "cardinality" = "array",
      "fields" = {
        "error_ref" = {
          "cardinality" = "scalar",
        },
        "return_value" = {
          "cardinality" = "scalar",
        },
        "parameter_refs" = {
          "cardinality" = "array",
        },
      },
      "any_of" = [
        ["error_ref"],
        ["return_value"],
        ["parameter_refs"],
      ],
    },
    "ecspect.target.module_parameter" = {
      "cardinality" = "array",
      "fields" = {
        "name" = {
          "cardinality" = "scalar",
        },
        "pre_value" = {
          "cardinality" = "scalar",
        },
        "post_value" = {
          "cardinality" = "scalar",
        },
      },
      "any_of" = [
        ["name"],
        ["pre_value"],
        ["post_value"],
      ],
    },
  },
  "record_references" = {
    "module_function_invocation" = {
      "source" = {
        "root" = "ecspect.target.module",
        "descend" = [
          {
            "field" = "invocation_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.module_invocation",
      },
    },
    "module_function_parameters" = {
      "source" = {
        "root" = "ecspect.target.module_invocation",
        "descend" = [
          {
            "field" = "parameter_refs",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.module_parameter",
      },
    },
    "module_function_error" = {
      "source" = {
        "root" = "ecspect.target.module_invocation",
        "descend" = [
          {
            "field" = "error_ref",
          },
        ],
      },
      "target" = {
        "root" = "error.code",
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "error.message",
            "value_type" = "string",
          },
        ],
      },
    },
    "module_file" = {
      "source" = {
        "root" = "ecspect.target.module",
        "descend" = [
          {
            "field" = "file_ref",
          },
        ],
      },
      "target" = {
        "root" = "file",
        "variant" = {
          "cases" = ["related_file", "source_file"],
        },
      },
    },
  },
}
