(
{
 name = "original_event_size",
 classes = ["application","clipboard","device_power","event_log","file","kernel","memory","module","peripheral","process","registry","scheduled_job","script","service"],
 requirements = { format_version = 1, domain = "endpoint" },
 schema = { format_version = 1, fields = (import "../../../library/original-event-size-fields.ncl") & { "network.protocol" = { cardinality = "scalar" }, "event.action" = { cardinality = "scalar" } } },
}
) & { schema = import "../../../library/original-event-unmapped.ncl" }
