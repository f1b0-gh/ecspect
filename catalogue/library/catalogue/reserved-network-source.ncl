# Source selections preserve the entire donor and add only class-specific minima.
let put = fun key value record => (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = value} in
let require = fun field => field & {required | force = true} in
let field = fun key value body => put "fields" (put key value body.fields) body in
let email = fun kind body =>
  let original = body.fields."ecspect.target.email_source" in
  let selected = put "fields" (put "source_class"
    (original.fields.source_class & {allowed_values = [kind]}) original.fields) original in
  field "ecspect.target.email_source" (require selected & {
    dependent_values = [{field = "direction_unmapped_code", equals = 99, any_of = [["direction_label"]]}],
  }) body
in {
  endpoints = fun body =>
    let selected = field "ecspect.target.endpoint_observation"
      (body.fields."ecspect.target.endpoint_observation" & {required = true, min_items = 1}) body in
    put "any_of" [["ecspect.target.event.src_endpoint_ref"], ["ecspect.target.event.dst_endpoint_ref"]] selected,
  ntp = fun body => field "event.ecspect.ntp" (require body.fields."event.ecspect.ntp") body,
  tunnel = fun body =>
    let selected = field "ecspect.target.event.network_context"
      {cardinality = "scalar", required = true, allowed_values = ["tunnel"]} body in
    field "event.ecspect.tunnel" (selected.fields."event.ecspect.tunnel" & {
      dependent_values = [{field = "unmapped.routing_scope_code", equals = 99,
        any_of = [["unmapped.routing_scope_label"], ["routing_scope_label"]]}],
    }) selected,
  message = fun body =>
    let selected = email "message" body in
    let context = selected.fields."ecspect.target.email_source" in
    field "ecspect.target.email_source" (context & {
      any_of = [["from_ref"], ["to_refs"]],
      one_of = [["domain_direction_ref"], ["scanning_host_direction_code"], ["direction_unmapped_code"]],
    }) selected,
  email_child = fun kind body =>
    let selected = email kind body in
    let context = selected.fields."ecspect.target.email_source" in
    let child_key = "%{kind}_ref" in
    let context_fields = put "uid_binding" (require context.fields.uid_binding)
      (put child_key (require (std.record.get child_key context.fields)) context.fields) in
    let with_context = field "ecspect.target.email_source" (put "fields" context_fields context) selected in
    if kind == "file" then
      let file = with_context.fields.file in
      let complete = fun branch => put "fields" (put "name"
        {cardinality = "scalar", required = true, min_length = 0} branch.fields) branch in
      let plain = complete file.variant.untagged in
      let native_file = put "fields" (put "type" (require plain.fields.type) plain.fields) plain in
      let variants = put "untagged" native_file
        (put "cases" (put "source_file" (complete file.variant.cases.source_file) file.variant.cases) file.variant) in
      let kind_field = file.fields."ecspect.kind" & {
        dependent_values = [{field = "unmapped_code", equals = 99, any_of = [["label"]]}],
      } in
      let full_file = put "variant" variants (put "fields" (put "ecspect.kind" kind_field file.fields) file) in
      let with_file = field "file" full_file with_context in
      let reference = with_file.record_references.email_source_file_ref in
      put "record_references" (put "email_source_file_ref"
        (put "target" (put "variant" {untagged = true, cases = ["source_file"]} reference.target) reference)
        with_file.record_references) with_file
    else
      let url = with_context.fields.url in
      let branch = put "any_of" [["full"], ["path"]] url.variant.untagged in
      field "url" (put "variant" (put "untagged" branch url.variant) url) with_context,
}
