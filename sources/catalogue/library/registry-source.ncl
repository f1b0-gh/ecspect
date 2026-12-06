# Complete registry source occurrences. Callers supply cardinality and reference roots.
let c = import "composition.ncl" in
let scalar = {cardinality = "scalar"} in
let common_fields = {
  registry_ref = scalar & {required = true},
  path_ref = scalar,
  hive_ref = scalar,
  key_ref = scalar,
  modified_time_millis = scalar & {minimum = -9223372036854775808, maximum = 9223372036854775807},
  modified_time_dt_text = scalar & {lexical = "ocsf_datetime"},
  is_system = scalar,
} in
let path_rules = {
  one_of = [["path_ref"], ["key_ref"]],
  not_together = [["path_ref", "key_ref"], ["path_ref", "hive_ref"]],
  dependent_any_of = {hive_ref = [["key_ref"]]},
} in
let types = ["REG_BINARY", "REG_DWORD", "REG_DWORD_BIG_ENDIAN", "REG_EXPAND_SZ", "REG_LINK", "REG_MULTI_SZ", "REG_NONE", "REG_QWORD", "REG_SZ"] in
let reference = fun cfg source_leaf native_leaf descent refinements => {
  source = {root = cfg.root, descend = cfg.path @ [{field = source_leaf}]},
  target = {root = "registry", descend = descent, value_type = "string"} & refinements,
  within = {kind = "source_ancestor_reference", depth = cfg.depth, field = "registry_ref", target_field = native_leaf},
} in
let data_fields = {
  binary_ref = scalar,
  integer_ref = scalar,
  string_ref = scalar,
  string_list_refs = {cardinality = "array"},
} in
let data_references = fun cfg => {
  "%{cfg.prefix}_binary" = reference cfg "%{cfg.source_prefix}binary_ref" "data.bytes" [{field = "data"}, {field = "bytes"}] {},
  "%{cfg.prefix}_integer" = reference cfg "%{cfg.source_prefix}integer_ref" "data.strings" [{field = "data"}, {field = "strings"}] {predicates = {lexical = cfg.integer_lexical}},
  "%{cfg.prefix}_string" = reference cfg "%{cfg.source_prefix}string_ref" "data.strings" [{field = "data"}, {field = "strings"}] {},
  "%{cfg.prefix}_strings" = reference cfg "%{cfg.source_prefix}string_list_refs" "data.strings" [{field = "data"}, {field = "strings"}] {},
} in
{
  key_body = fun cfg => {
    cardinality = cfg.cardinality,
    fields = c.fields {common = common_fields, key = {security_descriptor = scalar & {min_length = 0}}},
  } & path_rules,
  value_body = fun cfg => {
    cardinality = cfg.cardinality,
    fields = c.fields {common = common_fields, slots = data_fields, value = {
      name_ref = scalar & {required = true},
      is_default = scalar,
      type_ref = scalar,
      unmapped_type_code = scalar & {allowed_values = [0, 99]},
      deprecated_type_code = scalar & {allowed_values = [9]},
      type_label = scalar & {min_length = 0},
      data = scalar,
      value_json = scalar & {min_length = 0},
      data_binary_ref = scalar,
      data_integer_ref = scalar,
      data_string_ref = scalar,
      data_string_list_refs = {cardinality = "array"},
    }},
    variant = {
      field = "data",
      required = false,
      untagged = {forbidden = ["value_json", "data_binary_ref", "data_integer_ref", "data_string_ref", "data_string_list_refs"]},
      cases = {
        opaque_json = {fields = {value_json = scalar & {required = true}}, forbidden = ["data_binary_ref", "data_integer_ref", "data_string_ref", "data_string_list_refs"]},
        native_binary = {fields = {data_binary_ref = scalar & {required = true}}, forbidden = ["value_json", "data_integer_ref", "data_string_ref", "data_string_list_refs"]},
        native_integer = {fields = {data_integer_ref = scalar & {required = true}}, forbidden = ["value_json", "data_binary_ref", "data_string_ref", "data_string_list_refs"]},
        native_string = {fields = {data_string_ref = scalar & {required = true}}, forbidden = ["value_json", "data_binary_ref", "data_integer_ref", "data_string_list_refs"]},
        native_strings = {fields = {data_string_list_refs = {cardinality = "array", required = true}}, forbidden = ["value_json", "data_binary_ref", "data_integer_ref", "data_string_ref"]},
      },
    },
    one_of = path_rules.one_of,
    dependent_any_of = path_rules.dependent_any_of,
    not_together = path_rules.not_together @ [["type_ref", "unmapped_type_code"], ["type_ref", "deprecated_type_code"], ["unmapped_type_code", "deprecated_type_code"]],
    dependent_values = [{field = "unmapped_type_code", equals = 99, any_of = [["type_label"]]}],
  },
  path_references = fun cfg => {
    "%{cfg.prefix}_owner" = {source = {root = cfg.root, descend = cfg.path @ [{field = "registry_ref"}]}, target = {root = "registry"}},
    "%{cfg.prefix}_path" = reference cfg "path_ref" "path" [{field = "path"}] {},
    "%{cfg.prefix}_hive" = reference cfg "hive_ref" "hive" [{field = "hive"}] {},
    "%{cfg.prefix}_key" = reference cfg "key_ref" "key" [{field = "key"}] {},
  },
  value_references = fun cfg => c.fields {slots = data_references {
    root = cfg.root, path = cfg.path, prefix = cfg.prefix, depth = cfg.depth, source_prefix = "", integer_lexical = "long_decimal",
  }, values = {
    "%{cfg.prefix}_name" = reference cfg "name_ref" "value" [{field = "value"}] {},
    "%{cfg.prefix}_type" = reference cfg "type_ref" "data.type" [{field = "data"}, {field = "type"}] {predicates = {allowed_values = types}},
  }, generic = data_references {
    root = cfg.root, path = cfg.path, prefix = "%{cfg.prefix}_data", depth = cfg.depth, source_prefix = "data_", integer_lexical = "integer_decimal",
  }},
  json_text = fun cfg => {
    "%{cfg.prefix}_data_json" = {source = {root = cfg.root, descend = cfg.path @ [{field = "value_json"}]}},
  },
}
