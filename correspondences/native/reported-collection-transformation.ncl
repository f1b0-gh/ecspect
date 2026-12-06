fun donor =>
{
  format_version = donor.format_version,
  id = "ocsf.%{donor.source.class}.reported_collection_transformations",
  source = donor.source,
  routes = donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_collection_transformations",
    meaning = "Retain each reported transformation in collection order. Keep the reported definition identity and language, and preserve both time representations independently after checking exact instant agreement. Definition names or UIDs come only from the selected source occurrence.",
    records = {
      source_path = ["metadata", "transformation_info_list"],
      source_object = "transformation_info",
      target_collection = "event.ecspect.collection_transformation",
      fields = [
        {source = "name", target = "definition_name"},
        {source = "lang", target = "language"},
      ],
      identity = {
        kind = "separate",
        target = "definition_uid",
        numeric_target = "definition_uid_numeric",
        modeled_numeric = true,
      },
      timestamps = [{
        source_field = "time",
        source_datetime_field = "time_dt",
        target_millis = "time_millis",
        target_datetime = "time_dt",
      }],
      linked_records = [],
    },
  },
}
