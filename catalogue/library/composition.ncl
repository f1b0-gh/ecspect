# Unique ownership for maintained catalogue components, promoted from the pilot.
# Identity checking adapted from Nickeling's nickel-tf composition helper.
# Field fragments have unique owners; arrays and relationship rules stay explicit.
let reject = fun message => message | std.contract.from_predicate (fun _ => false) in
let merge_unique = fun left right =>
  if std.array.any (fun key => std.record.has_field key left) (std.record.fields right)
  then reject "Duplicate field composition identity"
  else left & right
in
{
  fields = fun components =>
    std.array.fold_left merge_unique {} (std.record.values components),
  # Explicit component lists preserve admission; absent sections are errors.
  selected_fields = fun section components =>
    std.array.fold_left merge_unique {} (std.array.map (std.record.get section) components),
  required_scalar = {
    cardinality | std.contract.Equal "scalar" = "scalar",
    required | std.contract.Equal true = true,
  },
  port = {
    cardinality | std.contract.Equal "scalar" = "scalar",
    minimum | std.contract.from_predicate (fun n => std.is_number n && n >= 0) = 0,
    maximum | std.contract.from_predicate (fun n => std.is_number n && n <= 65535) = 65535,
  },
}
