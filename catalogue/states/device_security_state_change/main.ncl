let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
let existing = (
let before_whois = (
((
(((
(# State metadata stays local; the complete schema has one shared owner.
(import "metadata.ncl") & {schema = import "../../library/catalogue/discovery-bodies/device_security_state_change/main.ncl"}
) & {schema = {fields = import "../../library/original-event-size-fields.ncl"}}
) & { schema = import "../../library/original-event-unmapped.ncl" }
) & {schema={fields=import "../../library/event-aggregation-count-fields.ncl"}}
) & {schema={fields=import "../../library/event-result-fields.ncl"}}

) & {schema={fields=import "../../library/aggregate-window-fields.ncl"}}) & {schema={fields={"event.timezone"={cardinality="scalar"}}}}
) in before_whois & {schema = (import "../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"}
) in
let matched = import "../../library/matched-indicator-malware.ncl" in
(std.record.remove "schema" existing) & {schema = existing.schema & matched}

) in
let extend = import "../../library/reported-scalar-fields.ncl" in
extend ["device_config_state_change"] previous

) in
let extend = import "../../library/reported-observations.ncl" in
extend ["prev_security_states","security_states"] previous

) in
let extend = import "../../library/reported-class-codes.ncl" in
extend ["device_config_state_change"] previous
) in
let model = import "../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../library/reported-event-severity.ncl" in
admit definition
