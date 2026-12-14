# Original source channels; normalized dates never imply original slot presence.
let c = import "../../composition.ncl" in
let scalar = {cardinality = "scalar"} in
let pointer = {cardinality = "scalar", min_length = 1} in
let raw_keyword = {cardinality = "scalar", raw_type = "keyword", min_length = 0} in
let relationship = fun branch => {
  root = "entity.relationships.%{branch}",
  descend = [{field = "entity"}, {field = "id"}], value_type = "string",
} in
let bindings = {
  original = {root = "entity.raw.credential_uid", value_type = "string"},
  owns = relationship "owns",
  administers = relationship "administers",
  depends_on = relationship "depends_on",
} in
let references = c.fields (std.record.map (fun binding target_route => {
  "discovery_session_credential_%{binding}_occurrence" = {
    source = {root = "ecspect.target", descend = [
      {field = "session", variant = binding}, {field = "credential_occurrence_ref"},
    ]},
    target = target_route,
  },
  "discovery_session_credential_%{binding}_uid" = {
    source = {root = "ecspect.target", descend = [
      {field = "session", variant = binding}, {field = "credential_uid_ref"},
    ]},
    target = target_route,
    within = {kind = "source_entry_reference", depth = 1, field = "credential_occurrence_ref"},
  },
}) bindings) in
# Keep structured native owners and native cardinality; pinned relationship IDs remain arrays.
let native_relationship = fun prior =>
  let entity_rule = prior.fields.entity in
  (std.record.remove "fields" prior) & {fields = (std.record.remove "entity" prior.fields) & {
    entity = (std.record.remove "fields" entity_rule) & {fields =
      (std.record.remove "id" entity_rule.fields) & {
        id = std.record.remove "cardinality" entity_rule.fields.id,
      }},
  }} in
{
  metadata_channels = ["created_time_millis", "created_time_dt_text", "expiration_time_millis", "expiration_time_dt_text", "expiration_reason", "mfa_used", "is_remote", "is_vpn", "issuer", "terminal", "identical_count", "identical_count_decimal"],
  identity_channels = ["uid_ref", "uuid_ref", "uid_alt_ref", "credential_binding", "credential_occurrence_ref", "credential_uid_ref"],
  select = fun body =>
    let prior = body.fields."ecspect.target.session" in
    # Only the exact legacy root predicate is replaced. Other caller predicates stay owned by that caller.
    let retained = if std.record.has_field "any_of" body && body.any_of == [["entity.id"], ["ecspect.target.session"]]
      then std.record.remove "any_of" body else body in
    (std.record.remove "fields" (std.record.remove "record_references" retained)) & {
      fields = (std.record.remove "ecspect.target.session"
        (std.record.remove "entity.relationships.owns"
          (std.record.remove "entity.relationships.administers"
            (std.record.remove "entity.relationships.depends_on" body.fields)))) & {
        "entity.relationships.owns" = native_relationship body.fields."entity.relationships.owns",
        "entity.relationships.administers" = native_relationship body.fields."entity.relationships.administers",
        "entity.relationships.depends_on" = native_relationship body.fields."entity.relationships.depends_on",
        "entity.raw.uid" = raw_keyword,
        "entity.raw.uid_alt" = raw_keyword,
        "entity.raw.uuid" = raw_keyword,
        "entity.raw.credential_uid" = raw_keyword,
        "entity.reference" = {},
        "ecspect.target" = {cardinality = "scalar", fields = {
        session = (std.record.remove "fields" prior) & {
          cardinality = "scalar",
          fields = c.fields {
            retained = prior.fields,
            original = {
              uid_ref = pointer, uuid_ref = pointer, uid_alt_ref = pointer,
              created_time_millis = scalar, expiration_time_millis = scalar,
              created_time_dt_text = scalar & {lexical = "ocsf_datetime"},
              expiration_time_dt_text = scalar & {lexical = "ocsf_datetime"},
              credential_binding = scalar,
              credential_occurrence_ref = pointer,
              credential_uid_ref = pointer,
            },
          },
          dependent_any_of = {
            credential_binding = [["credential_occurrence_ref", "credential_uid_ref"]],
            credential_occurrence_ref = [["credential_binding", "credential_uid_ref"]],
            credential_uid_ref = [["credential_binding", "credential_occurrence_ref"]],
          },
          variant = {field = "credential_binding", required = false,
            untagged = {forbidden = ["credential_occurrence_ref", "credential_uid_ref"]},
            cases = std.record.map (fun binding target_route => {fields = {
              credential_occurrence_ref = {required = true},
              credential_uid_ref = {required = true},
            }}) bindings,
          },
        }}},
      },
      record_references = c.fields {
        retained = body.record_references,
        credential = references,
        identity = {
          discovery_session_uid = {
            source = {root = "ecspect.target", descend = [{field = "session"}, {field = "uid_ref"}]},
            target = {root = "entity.id", value_type = "string", alternatives = [
              {root = "entity.raw.uid", value_type = "string"},
            ]},
          },
          discovery_session_uuid = {
            source = {root = "ecspect.target", descend = [{field = "session"}, {field = "uuid_ref"}]},
            target = {root = "entity.id", value_type = "string", predicates = {lexical = "uuid"}, alternatives = [
              {root = "entity.raw.uuid", value_type = "string", predicates = {lexical = "uuid"}},
            ]},
          },
          discovery_session_alternate = {
            source = {root = "ecspect.target", descend = [{field = "session"}, {field = "uid_alt_ref"}]},
            target = {root = "entity.id", value_type = "string", alternatives = [
              {root = "entity.reference", value_type = "string"},
              {root = "entity.raw.uid_alt", value_type = "string"},
            ]},
          },
        },
      },
    },
}
