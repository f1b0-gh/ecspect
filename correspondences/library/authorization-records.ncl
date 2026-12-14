# Reuse the qualified policy/group codecs; only the owning association differs.
let email = import "../native/email_activity_classifications.ncl" in
let policy = std.array.at 0 (std.array.at 0 email.anchored_record_groups).linked_records in
let payload = std.record.remove "binding" (std.record.remove "owner_endpoint" (std.record.remove "target_endpoint" policy)) in
{
 id="authorizations",
 meaning="Preserve each reported authorization occurrence, its free decision text, policy and policy group. Equal policies remain distinct; unconverted members are reported. No outcome, action, actor or publication deduplication is inferred.",
 records={
  source_path=["authorizations"], source_object="authorization",
  target_collection="event.ecspect.security_control.authorizations",
  fields=[{source="decision",target="decision"}],
  linked_records=[payload & {
   binding="security_control_authorization_policy",
   inline_reference={source="event.ecspect.security_control.authorizations.policy_ref",select_alternative=true},
  }],
 },
}
