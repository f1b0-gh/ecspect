# Select existing definitions; Rust resolves names, versions and applicability.
# Closed inputs keep field rules in their catalogue owner, never in a dataset.
let named = fun selected_kind selection =>
  let checked = selection | { id | String, name | String } in
  std.deep_seq checked (checked & { kind = selected_kind })
in
{
  event = fun selection =>
    let checked = selection | {
      id | String,
      class | String,
      activity | String,
      profiles | Array { domain | String, name | String },
    } in
    std.deep_seq checked (checked & { kind = "event" }),
  state = named "state",
  record = named "record",
}
