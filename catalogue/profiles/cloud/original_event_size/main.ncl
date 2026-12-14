(
{
 name = "original_event_size",
 classes = ["api_activity"],
 requirements = { format_version = 1, domain = "cloud" },
 schema = { format_version = 1, fields = import "../../../library/original-event-size-fields.ncl" },
}
) & { schema = import "../../../library/original-event-unmapped.ncl" }
