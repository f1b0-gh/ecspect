((
{
  class = "drone_flight",
  domain = "aviation",
  compatible_event_category = [],
  uncategorized_reason = "Remote ID drone observations do not inherently describe a network connection, a process or another ECS event category.",
  activities = [
    {name = "capture", description = "Capture of Remote ID unmanned aircraft information."},
    {name = "record", description = "Recording of unmanned aircraft activity."},
  ],
  schema = (import "../../../library/aviation-context.ncl") & {fields =
    (import "../../../library/original-event-size-fields.ncl") & {
      "event.ecspect.aviation".fields.destination_endpoint_ref.required = true,
    },
  },
}
) & { schema = import "../../../library/original-event-unmapped.ncl" }
) & {schema={fields=import "../../../library/event-aggregation-count-fields.ncl"}}
