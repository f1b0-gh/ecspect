{
  format_version = 1,
  id = "ocsf.authentication.observation_flags",
  source = {
    version = "1.9.0",
    nickel_sha256 = "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee",
    class = "authentication",
    class_uid = 3002,
  },
  routes = [
    { source_activities = [1], target = { kind = "event", definition = "events/identity/authentication", activity = "logon", profiles = ["profiles/identity/authentication_observation"] } },
    { source_activities = [2], target = { kind = "event", definition = "events/identity/session", activity = "end", profiles = ["profiles/identity/authentication_observation"] } },
    { source_activities = [3,4], target = { kind = "event", definition = "events/identity/authentication", activity = "ticket_request", profiles = ["profiles/identity/authentication_observation"] } },
    { source_activities = [5], target = { kind = "event", definition = "events/identity/authentication", activity = "ticket_renewal", profiles = ["profiles/identity/authentication_observation"] } },
    { source_activities = [6], target = { kind = "event", definition = "events/identity/authentication", activity = "preauth", profiles = ["profiles/identity/authentication_observation"] } },
    { source_activities = [7], target = { kind = "event", definition = "events/identity/authentication", activity = "account_switch", profiles = ["profiles/identity/authentication_observation"] } },
    { source_activities = [0,99], target = { kind = "record", definition = "records/unclassified" } },
  ],
  rules = [
    { source_field = "is_mfa", target_path = "event.ecspect.authentication.mfa_used", target_object = "objects/extensions/authentication_observation", operation = "identity_boolean",
      meaning = "MFA usage stated for this authentication event. Preserve absence versus false. Do not infer successful authentication, a created session, factors, or user.target." },
    { source_field = "is_remote", target_path = "event.ecspect.authentication.is_remote", target_object = "objects/extensions/authentication_observation", operation = "identity_boolean",
      meaning = "The attempted authentication is over a remote connection. This is an event observation, not a claim about a persisted session or a derived network topology." },
    { source_field = "is_cleartext", target_path = "event.ecspect.authentication.credentials_cleartext", target_object = "objects/extensions/authentication_observation", operation = "identity_boolean",
      meaning = "The source states whether authentication credentials were passed in clear text. Do not infer this from a protocol, URL or TLS flag, and do not copy credentials." },
    { source_field = "is_new_logon", target_path = "event.ecspect.authentication.is_new_logon", target_object = "objects/extensions/authentication_observation", operation = "identity_boolean",
      meaning = "The source states a logon from a device not previously seen or a first-time account logon. Preserve this combined source observation; do not invent which disjunct caused it or an anomaly verdict." },
  ],
}
