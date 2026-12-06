# Source cardinalities and vocabularies are checked against the pinned OCSF class.
let routing = import "application_security_posture_finding_count.ncl" in
let shared = import "ticket_records.ncl" in
let guards = [
  {path="entity.sub_type",predicate="text_equals",value="application_security_posture_finding"},
  {path="event.ecspect.finding_context.source_family",predicate="text_equals",value="primary"}
] in
{
  format_version=1,
  id="ocsf.application_security_posture_finding.tickets",
  source=routing.source,
  routes=std.array.map (fun route => {
    source_activities=route.source_activities,
    target=if route.target.kind == "record" then
      {kind="record",definition="records/unclassified_finding"}
    else {kind="event",definition=route.target.definition,activity=route.target.activity,
           profiles=["profiles/findings/original_size_primary"]},
    context=guards
  }) routing.routes,
  rules=[],
  source_owned_groups=[shared.group]
}
