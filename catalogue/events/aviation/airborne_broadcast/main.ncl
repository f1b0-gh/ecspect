(((
{
  class = "airborne_broadcast",
  domain = "aviation",
  compatible_event_category = [],
  uncategorized_reason = "ADS-B reports aircraft observations, including manned aircraft; these observations do not inherently describe network communication or another ECS event category.",
  activities = [
    {name = "capture", description = "Capture of ADS-B aircraft information."},
    {name = "record", description = "Recording of ADS-B aircraft information."},
  ],
  schema = (import "../../../library/aviation-context.ncl") & {
    fields = import "../../../library/original-event-size-fields.ncl",
  },
}
) & { schema = import "../../../library/original-event-unmapped.ncl" }
) & {schema={fields=import "../../../library/event-aggregation-count-fields.ncl"}}
) & {schema={fields=import "../../../library/event-result-fields.ncl"}}
