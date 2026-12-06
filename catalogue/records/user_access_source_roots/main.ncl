let body = import "../../events/identity/entitlement_change/source-body.ncl" in
let select = import "../../library/catalogue/reserved-activity-source.ncl" in
let selected = select.select "user_access" body in
{record = "user_access_source_roots", deprecated = true, schema =
  (std.record.remove "fields" selected) & {fields =
    (std.record.remove "user.target" selected.fields) & {
      "user.target" = selected.fields."user.target" & {required | force = true},
    }},
}
