(
# Additive independent-context constraints for the source byte-count projection.
{"name"="original_event_size","classes"=["email"],"requirements"={"format_version"=1,"domain"="messaging"},"schema"={"format_version"=1,"fields"=((import "../../../library/original-event-size-fields.ncl") & {})}}
) & { schema = import "../../../library/original-event-unmapped.ncl" }
