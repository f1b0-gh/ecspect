fun donor =>
{
  format_version = donor.format_version,
  id = "ocsf.%{donor.source.class}.reported_process_identity",
  source = donor.source,
  routes = donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_process_identity",
    meaning = "Preserve the identity of the process reported in this class's process role. Keep the producer UID, common UUID and exact signed numeric UID as distinct slots. Preserve the selected activity and independently supplied context.",
    records = {
      source_path = ["process"],
      source_object = "process",
      require_source = true,
      target_collection = "process",
      target_shape = "scalar",
      fields = [],
      linked_records = [],
      identity = {
        kind = "tuple",
        target = "entity_id",
        layout = "ecspect.identity.layout",
        alternate = "cpid",
        tags = {
          producer = "producer",
          alternate = "common",
          producer_alternate = "producer_common",
          producer_numeric = "producer_numeric",
          producer_alternate_numeric = "producer_common_numeric",
        },
      },
    },
  },
}
