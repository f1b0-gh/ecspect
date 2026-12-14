# Extend the classified SBOM state with the same owned references as the source record.
let fallback = import "../records/software_sbom_source_roots/main.ncl" in
let context_path = "event.ecspect.sbom_source_context" in
let native_context = fallback.schema.fields."%{context_path}" in
let bindings = fallback.schema.record_references in
let put = fun key value record => std.record.remove key record & {"%{key}" = value} in
fun definition =>
  let schema = definition.schema in
  let context = schema.fields."%{context_path}" in
  let fields = context.fields & {
    package_ref = std.record.remove "required" native_context.fields.package_ref,
    component_refs = std.record.remove "required" native_context.fields.component_refs,
  } in
  let optional_context = (put "fields" fields context) & {
    dependent_any_of = {component_refs = [["package_ref"]]},
  } in
  let extended = put "fields" (put context_path optional_context schema.fields) schema in
  put "schema" (put "record_references" (schema.record_references & {
    primary_sbom_source_package = bindings.primary_sbom_source_package,
    primary_sbom_source_components = bindings.primary_sbom_source_components,
  }) extended) definition
