let donor = import "compliance_finding_compliance_status_code.ncl" in
let text_arrays = std.array.map (fun field => {
  source = field, target = field, source_encoding = {kind = "text_array"},
}) ["requirements", "standards", "status_details"] in
{
  format_version = 1,
  id = "ocsf.compliance_finding.reported_compliance",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/finding_source_roots",
    } else route & {
      target.profiles | force = ["profiles/findings/finding_lifecycle", "profiles/findings/compliance_finding_context"],
    }
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_compliance",
    meaning = "Construct the reported parent compliance context. Keep the producer status code separate from the normalized check status. Preserve source text, ordered lists and typed control parameters. Prepend the deprecated scalar status detail to the active list, retaining any supplied list entries in order. Child checks, assessments, standards articles and references are reported as unconverted source paths.",
    records = {
      source_path = ["compliance"],
      source_object = "compliance",
      target_collection = "event.ecspect.compliance",
      target_shape = "scalar",
      require_source = true,
      fields = [
        {source = "category", target = "control_category"},
        {source = "control", target = "control"},
        {source = "desc", target = "description"},
        {source = "status_code", target = "status_code"},
      ] @ text_arrays,
      prepend_scalar_text = {source = "status_detail", target = "status_details"},
      inline_text_records = {
        source = "control_parameters",
        target = "parameters",
        fields = [
          {source = "name", target = "name"},
          {source = "value", target = "value"},
          {source = "values", target = "values", source_encoding = {kind = "text_array"}},
        ],
      },
      enumerations = [{
        source = "status_id",
        source_label = "status",
        target = "status",
        target_label = "status_label",
        target_unmapped = "unmapped.status_code",
        label_policy = "preserve_reported",
        known_values = [
          {source_id = 1, target_value = "pass"},
          {source_id = 2, target_value = "warning"},
          {source_id = 3, target_value = "fail"},
        ],
      }],
      linked_records = [],
    },
  },
}
