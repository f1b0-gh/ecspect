let existing = (
let before_whois = (
(import "../../library/query-native-owners.ncl") (
((
(((
(# State metadata stays local; the complete schema has one shared owner.
(import "metadata.ncl") & {schema = import "../../library/catalogue/discovery-bodies/network_interface_inventory/main.ncl"}
) & {schema = {fields = import "../../library/original-event-size-fields.ncl"}}
) & { schema = import "../../library/original-event-unmapped.ncl" }
) & {schema={fields=import "../../library/event-aggregation-count-fields.ncl"}}
) & {schema={fields=import "../../library/event-result-fields.ncl"}}

) & {schema={fields=import "../../library/aggregate-window-fields.ncl"}}) & {schema={fields={"event.timezone"={cardinality="scalar"}}}}

)
) in before_whois & {schema = (import "../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"}
) in
let matched = import "../../library/matched-indicator-malware.ncl" in
(std.record.remove "schema" existing) & {schema = existing.schema & matched}
