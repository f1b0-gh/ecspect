let previous = (
let existing = (
let before_whois = (
(import "../../library/query-native-owners.ncl") (
((
(((
(let body = import "../../library/catalogue/discovery-bodies/startup_inventory/main.ncl" in
let common = import "../../library/catalogue/discovery-source/common.ncl" in
let helper = import "../../library/catalogue/discovery-source/startup-child.ncl" in
let selected = helper.complete_process (helper.query_result (helper.select (common.select "startup_item_query" body))) [helper.process_root] in
# Source-specific state purpose; the generic native state remains a distinct selection.
# Retain the complete source body and restore the ordinary query-action requirement.
{
  name = "startup_inventory_source", deprecated = true, event_kind = "asset",
  requirements = {format_version = 1, domain = "endpoint", fields = {
    "@timestamp" = {type = "date"}, "event.dataset" = {type = "keyword"},
  }},
  schema = (std.record.remove "fields" selected) & {
    fields = (std.record.remove "event.action" selected.fields) & {
      "event.action" = body.fields."event.action",
    },
  },
}
) & {schema = {fields = import "../../library/original-event-size-fields.ncl"}}
) & { schema = import "../../library/original-event-unmapped.ncl" }
) & {schema={fields=import "../../library/event-aggregation-count-fields.ncl"}}
) & {schema={fields=import "../../library/event-result-fields.ncl"}}

) & {schema={fields=import "../../library/aggregate-window-fields.ncl"}}) & {schema={fields={"event.timezone"={cardinality="scalar"}}}}

)
) in
let with_whois = before_whois & {schema = (import "../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"} in
with_whois & {schema | force = (import "../../library/whois-conditional-roles.ncl") with_whois.schema}
) in
let matched = import "../../library/matched-indicator-malware.ncl" in
(std.record.remove "schema" existing) & {schema = existing.schema & matched}

) in
let extend = import "../../library/reported-actor-device.ncl" in
extend true true previous
