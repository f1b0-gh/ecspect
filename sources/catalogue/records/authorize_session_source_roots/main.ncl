let body = import "../../events/identity/session/source-body.ncl" in
let select = import "../../library/catalogue/reserved-activity-source.ncl" in
let authorization = import "../../profiles/identity/session_authorization_context/authorization-selection.ncl" in
let selected = select.select "authorize_session" body in
# Each existing actor-identity branch retains its own requirements AND the
# source authorization union. Conditional flat leaves refine the complete nested
# donor; all containing-reference routes and their owner geometry stay intact.
let refine = fun branch =>
  let alternatives = if std.record.has_field "any_of" branch then branch.any_of else [[]] in
  (std.record.remove "fields" (if std.record.has_field "any_of" branch then std.record.remove "any_of" branch else branch)) & {
    fields = branch.fields & authorization.fields & {
      "entity.attributes.permissions" = selected.fields."entity.attributes.permissions",
    },
    any_of = std.array.flatten (std.array.map (fun own =>
      std.array.map (fun source => own @ source) authorization.any_of
    ) alternatives),
  }
in {record = "authorize_session_source_roots", schema =
  (std.record.remove "variant" selected) & {
    variant = (std.record.remove "cases" (std.record.remove "untagged" selected.variant)) & {
      cases = std.record.map (fun name branch => refine branch) selected.variant.cases,
      untagged = refine selected.variant.untagged,
    },
  }
}
