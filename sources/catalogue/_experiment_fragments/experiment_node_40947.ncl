# The driver profile and fallback record share this file shape. The explicit
# source_file case can carry the reported path and executable specialization.
let file = import "experiment_node_40947_before_driver_file.ncl" in
let observed = file.variant.cases.source_file in
let kernel = import "../events/endpoint/kernel/main.ncl" in
let reported_path = kernel.schema.fields.file.variant.cases.source_file.fields.path in
let kinds = observed.fields.type.allowed_values in
let forbids_specialization = {forbidden = ["ecspect.kind.specialization"]} in
let extended = observed & {
  fields = {
    path = reported_path,
    "ecspect.kind.specialization" = {cardinality = "scalar", allowed_values = ["executable"]},
  },
  variant = {
    field = "type",
    required = false,
    untagged = forbids_specialization,
    cases = std.array.fold_left (fun cases => fun kind => cases & {
      "%{kind}" = if kind == "file" then {} else forbids_specialization,
    }) {} kinds,
  },
} in
file & {variant.cases.source_file | force = extended}
