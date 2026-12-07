let previous = (
{"name"="ntp_metadata","instantiated_as"="ntp","roles"=["target"],"state_graph"=false,"fields"=[{"path"="event.ecspect.ntp.version","type"="keyword",},{"path"="event.ecspect.ntp.root_delay_ms","type"="long",},{"path"="event.ecspect.ntp.root_dispersion_ms","type"="long",},{"path"="event.ecspect.ntp.precision_log2_seconds","type"="long",},{"path"="event.ecspect.ntp.stratum","type"="keyword","allowed_values"=["primary_server","secondary_server","unsynchronized","reserved"],}],}

) in
std.record.remove "fields" previous & {fields = previous.fields @ [{path = "event.ecspect.ntp.stratum_label", type = "keyword"}]}
