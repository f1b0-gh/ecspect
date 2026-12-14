(
# Additive independent-context constraints for the source byte-count projection.
{"name"="original_event_size","classes"=["finding","scan"],"requirements"={"format_version"=1,"domain"="findings"},"schema"={"format_version"=1,"fields"=((import "../../../library/original-event-size-fields.ncl") & {"entity.sub_type"={"cardinality"="scalar"}})}}
) & { schema = import "../../../library/original-event-unmapped.ncl" }
