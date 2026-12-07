let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let existing = (
let before_whois = (
((
(((
(# State metadata stays local; the complete schema has one shared owner.
(import "metadata.ncl") & {schema = import "../../library/catalogue/discovery-bodies/cloud_resource_inventory/main.ncl"}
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
let schema_json = import "../../library/scim-exact-schema-json.ncl" in
(std.record.remove "schema" previous) & {schema = previous.schema & schema_json}

) in
let extend = import "../../library/reported-databucket-relationships.ncl" in
extend previous

) in
let extend = import "../../library/reported-source-details.ncl" in
extend ["database"] previous

) in
let extend = import "../../library/reported-source-records.ncl" in
extend ["table"] previous

) in
let extend = import "../../library/reported-scalar-fields.ncl" in
extend ["cloud_resources_inventory_info"] previous

) in
let extend = import "../../library/reported-observations.ncl" in
extend ["container","idp"] previous

) in
let extend = import "../../library/reported-owned-objects.ncl" in
extend ["databucket"] previous
) in
let model = import "../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../library/reported-event-severity.ncl" in
admit definition
