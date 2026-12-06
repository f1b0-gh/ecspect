# Finite query subjects over complete reviewed bodies, with independent result rules.
let c = import "../../composition.ncl" in
let interfaces = import "network-interfaces.ncl" in
let sessions = import "session-source.ncl" in
let process_complete = import "../../process-source-complete.ncl" in
let scalar = {cardinality = "scalar"} in
let result = {
  fields = {
    "ecspect.target.query.result" = scalar,
    "ecspect.target.query.unmapped_result_code" = scalar & {allowed_values = [0, 99]},
    "ecspect.target.query.result_label" = scalar,
  },
  one_of = [["ecspect.target.query.result"], ["ecspect.target.query.unmapped_result_code"]],
  dependent_values = [{field = "ecspect.target.query.unmapped_result_code", equals = 99, any_of = [["ecspect.target.query.result_label"]]}],
} in
let process = fun body =>
  (std.record.remove "fields" (std.record.remove "record_references" body)) & {
    fields = (std.record.remove "event.ecspect.process_relationships.primary_ref" body.fields) & {
      "event.ecspect.process_relationships.primary_ref" = scalar & {required = true},
    },
    record_references = c.fields {
      retained = body.record_references,
      selected_identity = {
        discovery_primary_process_uid_slot = process_complete.record_references.finding_process_occurrence_uid_slot,
        discovery_primary_process_cpid_slot = process_complete.record_references.finding_process_occurrence_cpid_slot,
      },
    },
  } in
let file = (import "file-source.ncl").select in
# Prefetch reports a name, not a required file type. Its ordinary untagged case already has that minimum.
let prefetch = fun body =>
  let prior = body.fields.file in
  let reported = prior.variant.cases.source_file in
  let absent_kind = reported.variant.untagged in
  (std.record.remove "fields" body) & {fields = (std.record.remove "file" body.fields) & {
    file = (std.record.remove "variant" prior) & {
      variant = (std.record.remove "cases" prior.variant) & {
        cases = (std.record.remove "source_file" prior.variant.cases) & {
          source_file = (std.record.remove "variant" reported) & {
            variant = (std.record.remove "untagged" reported.variant) & {
              untagged = (std.record.remove "fields" absent_kind) & {
                fields = (std.record.remove "ecspect.kind.unmapped_code" absent_kind.fields) & {
                  "ecspect.kind.unmapped_code" = std.record.remove "required" absent_kind.fields."ecspect.kind.unmapped_code",
                },
              },
            },
          },
        },
      },
    },
  }} in
let connection = fun body =>
  let selected = process body in
  (std.record.remove "fields" (std.record.remove "dependent_values" (std.record.remove "not_together" selected))) & {
    fields = (std.record.remove "network.direction" selected.fields) & {
      "network.direction" = std.record.remove "required" selected.fields."network.direction",
      "ecspect.target.network.direction_unmapped_code" = scalar & {allowed_values = [0, 4, 99]},
      "ecspect.target.network.direction_label" = scalar,
    },
    any_of = [["network.direction"], ["ecspect.target.network.direction_unmapped_code"]],
    not_together = selected.not_together @ [["network.direction", "ecspect.target.network.direction_unmapped_code"]],
    dependent_values = selected.dependent_values @ [{field = "ecspect.target.network.direction_unmapped_code", equals = 99, any_of = [["ecspect.target.network.direction_label"]]}],
  } in
let module = fun body =>
  let selected = process body in
  let prior = selected.fields."ecspect.target.module" in
  (std.record.remove "fields" selected) & {fields = (std.record.remove "ecspect.target.module" selected.fields) & {
    "ecspect.target.module" = prior & {dependent_values = [{field = "unmapped_load_type_code", equals = 99, any_of = [["load_type_label"]]}]},
  }} in
let registry_value = fun body =>
  let prior = body.fields.registry in
  (std.record.remove "fields" body) & {fields = (std.record.remove "registry" body.fields) & {
    registry = (std.record.remove "fields" prior) & {fields = (std.record.remove "value" prior.fields) & {value = scalar & {required = true}}},
  }} in
let job = fun body =>
  (std.record.remove "dependent_values" body) & {
    dependent_values = body.dependent_values @ [{field = "ecspect.target.job.unmapped_type_code", equals = 99, any_of = [["entity.sub_type"]]}],
  } in
let session = fun body =>
  let selected = sessions.select body in
  let parent = selected.fields."ecspect.target" in
  (std.record.remove "fields" selected) & {fields = (std.record.remove "ecspect.target" selected.fields) & {
    "ecspect.target" = (std.record.remove "fields" parent) & {required = true,
      fields = (std.record.remove "session" parent.fields) & {
        session = parent.fields.session & {required = true},
      },
    },
  }} in
let service = fun body =>
  (std.record.remove "fields" body) & {fields = (std.record.remove "ecspect.target.service.source_layout" body.fields) & {
    "ecspect.target.service.source_layout" = scalar & {required = true, allowed_values = ["reported"]},
  }} in
let user = fun body =>
  (std.record.remove "fields" body) & {fields = (std.record.remove "user" body.fields) & {
    user = body.fields.user & {
      presence = {untagged = true, cases = ["inventory_subject"], max_occurrences = 1},
    },
  }} in
{
  query_result = result,
  select = fun schema_class => (match {
    "process_query" => process,
    "file_query" => file,
    "folder_query" => file,
    "win/registry_key_query" => fun body => body,
    "win/registry_value_query" => registry_value,
    "admin_group_query" => fun body => body,
    "job_query" => job,
    "kernel_object_query" => fun body => body,
    "module_query" => module,
    "network_connection_query" => connection,
    "networks_query" => interfaces.select,
    "peripheral_device_query" => fun body => body,
    "service_query" => service,
    "session_query" => session,
    "user_query" => user,
    "win/prefetch_query" => prefetch,
  }) schema_class,
}
