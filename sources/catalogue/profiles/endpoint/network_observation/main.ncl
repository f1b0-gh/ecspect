let original = (let original = ({"classes"=["application","clipboard","device_power","event_log","file","kernel","memory","module","peripheral","process","registry","scheduled_job","script","service"],"name"="network_observation","requirements"={"domain"="endpoint","format_version"=1},"schema"={"fields"={"event.action"={"cardinality"="scalar"},"network.protocol"={"cardinality"="scalar"}},"format_version"=1}}) in original & {schema={fields=import "../../../library/network-observation-fields.ncl", not_together | force = (if std.record.has_field "not_together" original.schema then original.schema.not_together else []) @ (import "../../../library/network-observation-exclusions.ncl")}}
) in
let endpoint = import "../../../library/network-observation-endpoint.ncl" in
let presence = if std.record.has_field "if_present" original.schema then original.schema.if_present else {} in
original & {schema = {fields = endpoint.fields, if_present | force = presence & endpoint.presence}}
