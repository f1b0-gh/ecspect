# Source-reported event aggregation; this declaration does not certify a window.
{
  name = "event_aggregation",
  instantiated_as = "aggregation",
  roles = ["target"],
  fields = [{ path = "event.ecspect.aggregation.count", type = "long" }],
}
