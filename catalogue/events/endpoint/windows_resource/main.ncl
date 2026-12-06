let previous = (
let existing = (
let before_whois = (
((
(((
# Preserve the existing actor, host, resource and occurrence-owner contracts.
let context = import "../../../records/windows_resource_context/main.ncl" in
{
  class = "windows_resource",
  domain = "endpoint",
  compatible_event_category = [],
  uncategorized_reason = "Generic Windows resource access can concern timers, semaphores or other kernel objects; neither file nor process nor another ECS category describes every supported resource.",
  activities = [{name = "access", description = "Observed access to a Windows resource by an independently identified actor on a host; success is not inferred."}],
  schema = context.schema & {fields = (import "../../../library/original-event-size-fields.ncl") & {
    "event.kind" = {required = true, cardinality = "scalar", allowed_values = ["event"]},
    "event.type" = {required = true, cardinality = "array", contains_any = ["access"]},
  }},
}
) & { schema = import "../../../library/original-event-unmapped.ncl" }
) & {schema={fields=import "../../../library/event-aggregation-count-fields.ncl"}}
) & {schema={fields=import "../../../library/event-result-fields.ncl"}}

) & {schema={fields=import "../../../library/aggregate-window-fields.ncl"}}) & {schema={fields={"event.timezone"={cardinality="scalar"}}}}
) in before_whois & {schema = (import "../../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"}
) in
let matched = import "../../../library/matched-indicator-malware.ncl" in
(std.record.remove "schema" existing) & {schema = existing.schema & matched}
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}
