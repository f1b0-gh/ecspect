# Shared exact logical action-target case; class selection and parents stay local.
let c = import "composition.ncl" in
let target_body = {
  "any_of" = [
    ["id"],
    ["name"],
  ],
  "dependent_any_of" = {
    "raw.uid_numeric" = [
      ["id"],
    ],
  },
  "fields" = {
    "attributes.permissions" = {
      "cardinality" = "array",
    },
    "ecspect.resource.description" = {
      "cardinality" = "scalar",
      "min_length" = 0,
    },
    "ecspect.resource.namespace" = {
      "cardinality" = "scalar",
      "min_length" = 0,
    },
    "id" = {
      "cardinality" = "scalar",
      "min_length" = 0,
    },
    "name" = {
      "cardinality" = "scalar",
      "min_length" = 0,
    },
    "raw.uid_alt" = {
      "cardinality" = "scalar",
      "min_length" = 0,
      "raw_type" = "keyword",
    },
    "raw.uid_numeric" = {
      "cardinality" = "scalar",
      "maximum" = 9223372036854775807,
      "minimum" = -9223372036854775808,
      "raw_type" = "long",
    },
    "sub_type" = {
      "cardinality" = "scalar",
      "min_length" = 0,
    },
  },
  "forbidden" = [
    "type",
    "ecspect.policy",
    "ecspect.ai_model",
    "ecspect.network_interface.source",
    "ecspect.network_interface.open_ports",
    "ecspect.network_interface.subnet_prefix_decimal",
    "ecspect.application",
    "ecspect.script",
    "ecspect.resource.resource_relationship",
    "ecspect.network_interface.hostname",
    "ecspect.network_interface.ip",
    "ecspect.resource.created_time_dt_text",
    "ecspect.resource.modified_time_dt_text",
    "ecspect.resource.created_at",
    "ecspect.resource.created_time_dt",
    "ecspect.resource.modified_at",
    "ecspect.resource.modified_time_dt",
    "ecspect.resource.version",
    "ecspect.resource.labels",
    "ecspect.resource.criticality",
    "ecspect.resource.criticality_label",
    "ecspect.resource.is_backed_up",
    "ecspect.resource.event_role",
    "ecspect.resource.event_role_label",
    "ecspect.resource.tags",
    "ecspect.resource.unmapped.criticality_code",
    "ecspect.resource.unmapped.event_role_code",
    "ecspect.resource.type_kind_ref",
    "ecspect.resource.type_label_ref",
    "ecspect.resource.unmapped_type_code",
    "ecspect.resource.data_json",
    "ecspect.resource.cloud_partition",
    "ecspect.resource.cloud_ref",
    "ecspect.resource.provider_ref",
    "ecspect.resource.region_ref",
    "ecspect.resource.zone_ref",
    "ecspect.resource.device_ref",
    "ecspect.resource.address_ref",
    "ecspect.resource.hostname_ref",
    "ecspect.resource.ip_ref",
    "ecspect.resource.file_ref",
    "ecspect.resource.size",
    "ecspect.resource.agent_refs",
  ],
} in
{
  target_case = target_body,
  cases = fun local_cases => c.fields {
    local = local_cases,
    logical = {"logical_group" = target_body},
  },
}
