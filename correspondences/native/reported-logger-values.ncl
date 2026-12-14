# Keep each reported logging stage as its own occurrence. A Logger name, code,
# or record identifier does not establish an ECS agent or observer role.
fun donor => {
  format_version = donor.format_version,
  id = "ocsf.%{donor.source.class}.reported_logger_values",
  source = donor.source,
  routes = donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_logger_values",
    meaning = "Preserve local logging facts and transmission time on each reported stage with its own embedded identity, without merging equal occurrences.",
    records = {
      source_path = ["metadata", "loggers"],
      source_object = "logger",
      target_collection = "event.ecspect.collection_logger",
      scope = ["binding", "embedded_entity"],
      fields = [
        {source = "name", target = "identity.name"},
        {source = "version", target = "identity.raw.version"},
        {source = "event_uid", target = "historical_record_uid"},
        {source = "log_format", target = "log_format"},
        {source = "log_level", target = "stage_log_level"},
        {source = "log_name", target = "stage_store_name"},
        {source = "log_provider", target = "stage_logging_provider"},
        {source = "log_version", target = "log_schema_version"},
      ],
      booleans = [{source = "is_truncated", target = "is_truncated"}],
      integers = [{
        source = "untruncated_size",
        target = "untruncated_size",
        decimal = {target = "untruncated_size_decimal", max_bytes = 32766},
      }],
      identity = {
        kind = "separate",
        target = "identity.id",
        numeric_target = "identity.raw.uid_numeric",
        modeled_numeric = true,
      },
      timestamps = [{
        source_field = "transmit_time",
        source_datetime_field = "transmit_time_dt",
        target_millis = "transmit_time_millis",
        target_datetime = "transmit_time_dt",
      }],
      linked_records = [],
    },
  },
}
