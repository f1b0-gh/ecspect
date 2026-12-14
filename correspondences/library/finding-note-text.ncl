# Source-owned notes need no duplicated reference array or invented identity.
fun seed declaration_id => {
  format_version = 1,
  id = declaration_id,
  source = seed.source,
  routes = seed.routes,
  rules = [],
  record_groups = [{
    id = "notes",
    source_object = "note",
    target_owner = "event.ecspect.note_observation",
    target_discriminator = "identity_binding",
    fields = [{source="comment",target="comment"}, {source="title",target="title"}, {source="uid",target="uid"}],
    timestamps = [
      {source_field="created_time",source_datetime_field="created_time_dt",target_millis="created_time_millis",target_datetime="created_time_dt"},
      {source_field="modified_time",source_datetime_field="modified_time_dt",target_millis="modified_time_millis",target_datetime="modified_time_dt"},
    ],
    partitions = [{source_path="notes",tag="contextual_note"}],
    meaning = "Construct contextual notes from the source notes array in source order, preserving equal notes as distinct occurrences and exact comment, title and UID text. The note UID identifies a source annotation, never a native action target. Missing stays absent and an empty array stays empty. Existing target notes must equal the entire generated collection; refuse conflicts atomically instead of merging or inferring associations. Creation and modification epochs retain exact signed integer milliseconds and datetime aliases retain original offset-bearing text, only when supplied. Paired representations must name the same exact millisecond instant; refuse invalid calendars, nonzero submillisecond precision, unknown offsets, leap seconds and UTC years outside 0001 through 9999. No missing representation or creation/modification ordering is inferred. Owner remains unconverted and is reported explicitly; the deprecated scalar finding comment is a separate remaining projection. This partial conversion does not certify complete source-event compliance.",
  }],
}
