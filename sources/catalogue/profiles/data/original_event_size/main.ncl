(
# Additive independent-context constraints for the source byte-count projection.
{"name"="original_event_size","classes"=["content","datastore"],"requirements"={"format_version"=1,"domain"="data"},"schema"={"format_version"=1,"fields"=((import "../../../library/original-event-size-fields.ncl") & {"network.protocol"={"cardinality"="scalar"},"event.action"={"cardinality"="scalar"}})}}
) & { schema = import "../../../library/original-event-unmapped.ncl" }
