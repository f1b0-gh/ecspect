(
{
 name = "original_event_size",
 classes = ["network","dns","http"],
 requirements = { format_version = 1, domain = "network" },
 schema = { format_version = 1, fields = (import "../../../library/original-event-size-fields.ncl") & { "network.protocol" = { cardinality = "scalar" }, "event.action" = { cardinality = "scalar" } } },
}
) & { schema = import "../../../library/original-event-unmapped.ncl" }
