let file_metadata = (import "../files.ncl").fields.file.fields."ecspect.kind" in
let file_source_kind = (import "../files.ncl").fields.file.variant.cases.source_file.variant in
let scalar = {cardinality = "scalar"} in
# The old folder view has directory-only predicates. New source callers retain the reported kind.
let directory_binary_fields = ["pe.imports", "elf.imports", "macho.imports", "pe.original_file_name", "pe.file_version", "ecspect.binary_observation", "pe.go_imports", "elf.go_imports", "macho.go_imports"] in
let file_case = fun prior =>
  let retained_kind = if std.record.has_field "variant" prior then std.record.remove "variant" prior else prior in
  (std.record.remove "fields" (std.record.remove "forbidden" retained_kind)) & {
    fields = (std.record.remove "name" (std.record.remove "type" prior.fields)) & {
      name = scalar & {required = true, min_length = 0},
      type = scalar & {allowed_values = ["file", "dir", "char_device", "block_device", "socket", "fifo", "symlink"]},
    },
    variant = file_source_kind,
    forbidden = std.array.filter (fun path => !(std.array.elem path directory_binary_fields)) prior.forbidden,
  } in
let file = fun body =>
  let prior = body.fields.file in
  (std.record.remove "fields" body) & {fields = (std.record.remove "file" body.fields) & {
    file = (std.record.remove "fields" (std.record.remove "variant" prior)) & {
      fields = (if std.record.has_field "ecspect.kind" prior.fields then std.record.remove "ecspect.kind" prior.fields else prior.fields) & {
        "ecspect.kind" = (if std.record.has_field "ecspect.kind" prior.fields then prior.fields."ecspect.kind" else file_metadata) & {
          dependent_values = [{field = "unmapped_code", equals = 99, any_of = [["label"]]}],
        },
      },
      variant = (std.record.remove "untagged" (std.record.remove "cases" prior.variant)) & {
        untagged = file_case prior.variant.untagged,
        cases = (std.record.remove "source_file" prior.variant.cases) & {
          source_file = file_case prior.variant.cases.source_file,
        },
      },
    },
  }} in
{select = file}
