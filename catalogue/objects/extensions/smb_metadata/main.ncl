let previous = (
{"name"="smb_metadata","instantiated_as"="smb","roles"=["target"],"state_graph"=false,"fields"=[{"path"="event.ecspect.smb.client_dialects","type"="keyword",},{"path"="event.ecspect.smb.dialect","type"="keyword",},{"path"="event.ecspect.smb.open_type","type"="keyword",},{"path"="event.ecspect.smb.share_name","type"="keyword",},{"path"="event.ecspect.smb.tree_uid","type"="keyword",},{"path"="event.ecspect.smb.share_type","type"="keyword","allowed_values"=["file","pipe","print"],},{"path"="event.ecspect.smb.response_ref","type"="keyword",}],}

) in
std.record.remove "fields" previous & {fields = previous.fields @ [{path = "event.ecspect.smb.share_type_label", type = "keyword"}]}
