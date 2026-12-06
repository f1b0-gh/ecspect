# Group facts share their existing identity/body codecs, without copying a schema.
let email = import "../native/email_activity_classifications.ncl" in
let policy = std.array.at 0 (std.array.at 0 email.anchored_record_groups).linked_records in
let group = std.array.at 0 policy.linked_records in
{
 id="assignee_group",
 meaning="Preserve the explicitly reported assignee group, exact identity tuple and assignment. Equal existing groups are not merged. Missing source preserves context; existing assignment conflicts refuse. No actor, outcome, class or publication idempotency is inferred.",
 records={
  source_path=["assignee_group"],source_object="group",target_collection="group",
  fields=group.fields,identity=group.identity,presence_constants=group.presence_constants,
  scope=["ecspect.context.role","assignee_group"],linked_records=[],
  root_reference={binding="finding_assignee_group",field="event.ecspect.finding_context.assignee_group_ref"},
 },
}
