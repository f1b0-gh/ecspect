let previous = (
{"name"="ssh_metadata","instantiated_as"="ssh","roles"=["target"],"state_graph"=false,"fields"=[{"path"="event.ecspect.ssh.protocol_version","type"="keyword",},{"path"="event.ecspect.ssh.authentication_type","type"="keyword","allowed_values"=["certificate_based","gssapi","host_based","keyboard_interactive","password","public_key"],}],}

) in
std.record.remove "fields" previous & {fields = previous.fields @ [{path = "event.ecspect.ssh.authentication_type_label", type = "keyword"}]}
