# The reported UID and each credential occurrence are separate source facts.
let targets = (import "../../catalogue/finding-body/action-targets.ncl").fields."entity.target" in
let credential = targets.variant.cases.credential in
let pool = "entity.target" in
let credential_scope = [targets.variant.field, "credential"] in
{
  last_activity_shape = credential.fields."lifecycle.last_activity",
  uid_only = {
    source = "credential_uid",
    identity = "id",
    reference = "user.credential_uid_ref",
    binding = "source_process_user_credential_uid_ref",
  },
  detailed = {
    source = "programmatic_credentials",
    source_record = "programmatic_credential",
    source_array = true,
    target_collection = pool,
    scope = credential_scope,
    inline_reference = {
      source = "event.ecspect.user_source_observation.user.programmatic_credential_refs",
      replay_original_list = true,
    },
    binding = "source_process_user_programmatic_credential_refs",
    fields = [
      {source = "uid", target = "id"},
      {source = "type", target = "sub_type"},
    ],
    date_pairs = [{
      source_millis = "last_used_time",
      source_datetime = "last_used_time_dt",
      target = "lifecycle.last_activity",
    }],
  },
}
