let previous = (
{"name"="dns_header","instantiated_as"="header","roles"=["target"],"state_graph"=false,"fields"=[{"path"="dns.ecspect.header.layout","type"="keyword","allowed_values"=["event","event_flags","query","answer","answer_flags"],},{"path"="dns.ecspect.header.flag_labels","type"="keyword",},{"path"="dns.ecspect.header.unmapped_opcode_code","type"="long",},{"path"="dns.ecspect.header.unmapped_response_code","type"="long",},{"path"="dns.ecspect.header.response_code_group","type"="keyword","allowed_values"=["unassigned","reserved"],}],}

) in
std.record.remove "fields" previous & {fields = previous.fields @ [{path = "dns.ecspect.header.response_code_label", type = "keyword"}]}
